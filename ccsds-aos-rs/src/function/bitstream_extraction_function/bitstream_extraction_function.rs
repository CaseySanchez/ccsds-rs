pub use crate::function::bitstream_extraction_function::BitstreamExtractionFunctionError;
pub use crate::function::bitstream_extraction_function::BitstreamExtractionOutput;

use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit::BitstreamProtocolDataUnit;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_DATA_POINTER_NO_IDLE_DATA;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_DATA_POINTER_ONLY_IDLE_DATA;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 732.0-B-5 - 4.3.3 Bitstream Extraction Function
pub struct BitstreamExtractionFunction {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    bitstream_data_loss_flag: bool,
}

impl BitstreamExtractionFunction {
    /// CCSDS 732.0-B-5 - 4.3.3 Bitstream Extraction Function
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier) -> Self {
        Self { global_virtual_channel_identifier, bitstream_data_loss_flag: false }
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn global_virtual_channel_identifier(&self) -> GlobalVirtualChannelIdentifier {
        self.global_virtual_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 4.3.3.2 Bitstream Extraction Function
    pub fn extract<'p>(&mut self, bitstream_protocol_data_unit: &'p [u8], loss_flag: bool) -> Result<Option<BitstreamExtractionOutput<'p>>, BitstreamExtractionFunctionError> {
        let bitstream_data_pointer = match BitstreamProtocolDataUnit::new(bitstream_protocol_data_unit) {
            Ok(bitstream_protocol_data_unit) => bitstream_protocol_data_unit.bitstream_protocol_data_unit_header().bitstream_data_pointer(),
            Err(bitstream_protocol_data_unit_error) => return Err(BitstreamExtractionFunctionError::BitstreamProtocolDataUnitError(bitstream_protocol_data_unit_error)),
        };

        self.bitstream_data_loss_flag |= loss_flag;

        let bitstream_data_zone_start = BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
        let bitstream_data_zone_bits = (bitstream_protocol_data_unit.len() - bitstream_data_zone_start) * 8;

        let number_of_bits = match bitstream_data_pointer {
            BITSTREAM_DATA_POINTER_ONLY_IDLE_DATA => return Ok(None),
            BITSTREAM_DATA_POINTER_NO_IDLE_DATA => bitstream_data_zone_bits,
            bitstream_data_pointer => {
                let number_of_bits = usize::from(bitstream_data_pointer) + 1;

                if number_of_bits > bitstream_data_zone_bits {
                    return Err(BitstreamExtractionFunctionError::InvalidBitstreamDataPointer);
                }

                number_of_bits
            },
        };

        let bitstream_data_end = bitstream_data_zone_start + number_of_bits.div_ceil(8);
        let bitstream_data_loss_flag = self.bitstream_data_loss_flag;

        self.bitstream_data_loss_flag = false;

        Ok(Some(BitstreamExtractionOutput { bitstream_data: &bitstream_protocol_data_unit[bitstream_data_zone_start..bitstream_data_end], number_of_bits, bitstream_data_loss_flag }))
    }
}

#[cfg(test)]
mod test {
    use crate::function::bitstream_extraction_function::BitstreamExtractionFunctionError;
    use crate::function::bitstream_extraction_function::BitstreamExtractionOutput;
    use crate::function::bitstream_extraction_function::bitstream_extraction_function::BitstreamExtractionFunction;
    use crate::service::test::global_virtual_channel_identifier;

    #[test]
    fn extracts_bitstream_data() {
        let mut bitstream_extraction_function = BitstreamExtractionFunction::new(global_virtual_channel_identifier(1, 2));

        assert!(bitstream_extraction_function.matches(&global_virtual_channel_identifier(1, 2)));
        assert!(!bitstream_extraction_function.matches(&global_virtual_channel_identifier(1, 1)));
        assert_eq!(bitstream_extraction_function.global_virtual_channel_identifier(), global_virtual_channel_identifier(1, 2));
        assert_eq!(bitstream_extraction_function.extract(&[0x3F, 0xFF, 0x12, 0x34, 0x56], false), Ok(Some(BitstreamExtractionOutput { bitstream_data: &[0x12, 0x34, 0x56], number_of_bits: 24, bitstream_data_loss_flag: false })));
        assert_eq!(bitstream_extraction_function.extract(&[0x00, 0x0B, 0xAB, 0xCA, 0x55], false), Ok(Some(BitstreamExtractionOutput { bitstream_data: &[0xAB, 0xCA], number_of_bits: 12, bitstream_data_loss_flag: false })));
        assert_eq!(bitstream_extraction_function.extract(&[0x00, 0x00, 0xAB, 0xCA, 0x55], false), Ok(Some(BitstreamExtractionOutput { bitstream_data: &[0xAB], number_of_bits: 1, bitstream_data_loss_flag: false })));
    }

    #[test]
    fn discards_only_idle_data_and_keeps_bitstream_data_loss_flag() {
        let mut bitstream_extraction_function = BitstreamExtractionFunction::new(global_virtual_channel_identifier(1, 2));

        assert_eq!(bitstream_extraction_function.extract(&[0x3F, 0xFE, 0x55, 0xAA, 0x55], true), Ok(None));
        assert_eq!(bitstream_extraction_function.extract(&[0x3F, 0xFE, 0x55, 0xAA, 0x55], false), Ok(None));
        assert_eq!(bitstream_extraction_function.extract(&[0x3F, 0xFF, 0x12, 0x34, 0x56], false), Ok(Some(BitstreamExtractionOutput { bitstream_data: &[0x12, 0x34, 0x56], number_of_bits: 24, bitstream_data_loss_flag: true })));
        assert_eq!(bitstream_extraction_function.extract(&[0x3F, 0xFF, 0x12, 0x34, 0x56], false), Ok(Some(BitstreamExtractionOutput { bitstream_data: &[0x12, 0x34, 0x56], number_of_bits: 24, bitstream_data_loss_flag: false })));
    }

    #[test]
    fn rejects_invalid_bitstream_protocol_data_units() {
        let mut bitstream_extraction_function = BitstreamExtractionFunction::new(global_virtual_channel_identifier(1, 2));

        assert_eq!(bitstream_extraction_function.extract(&[0x00, 0x18, 0x12, 0x34, 0x56], false), Err(BitstreamExtractionFunctionError::InvalidBitstreamDataPointer));
        assert!(matches!(bitstream_extraction_function.extract(&[0x00], false), Err(BitstreamExtractionFunctionError::BitstreamProtocolDataUnitError(_))));
    }
}
