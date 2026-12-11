pub use crate::function::bitstream_processing_function::BitstreamProcessingFunctionError;

use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BITSTREAM_DATA_ZONE_LENGTH_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_DATA_POINTER_NO_IDLE_DATA;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_DATA_POINTER_ONLY_IDLE_DATA;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::RESERVED_SPARE_RESERVED;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::bitstream_protocol_data_unit_header_mut::BitstreamProtocolDataUnitHeaderMut;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;

/// CCSDS 732.0-B-5 - 4.2.3 Bitstream Processing Function
pub struct BitstreamProcessingFunction<'c, 'b> {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    idle_pattern: &'c [u8],
    buffer: &'b mut [u8],
    number_of_bits: usize,
    released: bool,
}

impl<'c, 'b> BitstreamProcessingFunction<'c, 'b> {
    /// CCSDS 732.0-B-5 - 4.2.3.3 Bitstream Processing Function
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, idle_pattern: &'c [u8], buffer: &'b mut [u8]) -> Result<Self, BitstreamProcessingFunctionError> {
        if buffer.len() <= BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH || buffer.len() > BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH + BITSTREAM_DATA_ZONE_LENGTH_MAXIMUM {
            return Err(BitstreamProcessingFunctionError::InvalidBitstreamProtocolDataUnitLength);
        }

        if idle_pattern.is_empty() {
            return Err(BitstreamProcessingFunctionError::InvalidIdlePattern);
        }

        Ok(Self { global_virtual_channel_identifier, idle_pattern, buffer, number_of_bits: 0, released: false })
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn matches(&self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> bool {
        self.global_virtual_channel_identifier == *global_virtual_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn global_virtual_channel_identifier(&self) -> GlobalVirtualChannelIdentifier {
        self.global_virtual_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
    pub fn is_empty(&self) -> bool {
        self.released || self.number_of_bits == 0
    }

    /// CCSDS 732.0-B-5 - 4.2.3.2 Bitstream Processing Function
    pub fn process<'f, 'p>(&'f mut self, bitstream_data: BitstreamData<'p>) -> Result<BitstreamProcessing<'f, 'c, 'b, 'p>, BitstreamProcessingFunctionError> {
        if bitstream_data.number_of_bits > bitstream_data.buffer.len() * 8 {
            return Err(BitstreamProcessingFunctionError::InvalidNumberOfBits);
        }

        Ok(BitstreamProcessing { bitstream_processing_function: self, bitstream_data, bit_offset: 0 })
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
    pub fn release(&mut self) -> &[u8] {
        self.restart();

        let bitstream_data_pointer = match self.number_of_bits.checked_sub(1) {
            Some(last_valid_bit) => u16::try_from(last_valid_bit).unwrap_or(BITSTREAM_DATA_POINTER_ONLY_IDLE_DATA),
            None => BITSTREAM_DATA_POINTER_ONLY_IDLE_DATA,
        };

        self.released = true;

        self.bitstream_protocol_data_unit(bitstream_data_pointer)
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
    fn bitstream_data_zone_length(&self) -> usize {
        self.buffer.len() - BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH
    }

    /// CCSDS 732.0-B-5 - 4.2.3.2 Bitstream Processing Function
    fn restart(&mut self) {
        if self.released {
            self.number_of_bits = 0;
            self.released = false;
        }

        if self.number_of_bits == 0 {
            let bitstream_data_zone_start = BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

            for (index, octet) in self.buffer[bitstream_data_zone_start..].iter_mut().enumerate() {
                *octet = self.idle_pattern[index % self.idle_pattern.len()];
            }
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.3 Bitstream Data Pointer
    fn bitstream_protocol_data_unit(&mut self, bitstream_data_pointer: u16) -> &[u8] {
        match BitstreamProtocolDataUnitHeaderMut::new(&mut self.buffer[..BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH]) {
            Ok(mut bitstream_protocol_data_unit_header) => {
                let reserved_spare = bitstream_protocol_data_unit_header.set_reserved_spare(RESERVED_SPARE_RESERVED);
                let bitstream_data_pointer = bitstream_protocol_data_unit_header.set_bitstream_data_pointer(bitstream_data_pointer);

                if reserved_spare.is_err() || bitstream_data_pointer.is_err() {
                    unreachable!("reserved spare and bitstream data pointer are within their bit widths");
                }
            },
            Err(_) => unreachable!("bitstream protocol data unit length is validated in new"),
        }

        self.buffer
    }
}

/// CCSDS 732.0-B-5 - 4.2.3.2 Bitstream Processing Function
pub struct BitstreamProcessing<'f, 'c, 'b, 'p> {
    bitstream_processing_function: &'f mut BitstreamProcessingFunction<'c, 'b>,
    bitstream_data: BitstreamData<'p>,
    bit_offset: usize,
}

impl BitstreamProcessing<'_, '_, '_, '_> {
    /// CCSDS 732.0-B-5 - 4.2.3.2 Bitstream Processing Function
    pub fn next_bitstream_protocol_data_unit(&mut self) -> Option<&[u8]> {
        let bitstream_processing_function = &mut *self.bitstream_processing_function;

        bitstream_processing_function.restart();

        let bitstream_data_zone_bits = bitstream_processing_function.bitstream_data_zone_length() * 8;

        while bitstream_processing_function.number_of_bits < bitstream_data_zone_bits && self.bit_offset < self.bitstream_data.number_of_bits {
            let mut bit = 0u8;

            bit |= (self.bitstream_data.buffer[self.bit_offset / 8] >> (7 - self.bit_offset % 8)) & 0b1;

            let octet_index = BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH + bitstream_processing_function.number_of_bits / 8;
            let shift = 7 - bitstream_processing_function.number_of_bits % 8;

            bitstream_processing_function.buffer[octet_index] = (bitstream_processing_function.buffer[octet_index] & !(0b1 << shift)) | (bit << shift);
            bitstream_processing_function.number_of_bits += 1;
            self.bit_offset += 1;
        }

        if bitstream_processing_function.number_of_bits < bitstream_data_zone_bits {
            return None;
        }

        bitstream_processing_function.released = true;

        Some(bitstream_processing_function.bitstream_protocol_data_unit(BITSTREAM_DATA_POINTER_NO_IDLE_DATA))
    }
}

#[cfg(test)]
mod test {
    use crate::function::bitstream_processing_function::BitstreamProcessingFunctionError;
    use crate::function::bitstream_processing_function::bitstream_processing_function::BitstreamProcessingFunction;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::bitstream_data::bitstream_data::BitstreamData;

    const IDLE_PATTERN: [u8; 2] = [0x55, 0xAA];

    fn bitstream_processing_function(buffer: &mut [u8]) -> BitstreamProcessingFunction<'static, '_> {
        match BitstreamProcessingFunction::new(global_virtual_channel_identifier(1, 2), &IDLE_PATTERN, buffer) {
            Ok(bitstream_processing_function) => bitstream_processing_function,
            Err(bitstream_processing_function_error) => panic!("invalid bitstream processing function: {:?}", bitstream_processing_function_error),
        }
    }

    #[test]
    fn completes_bitstream_protocol_data_unit_with_idle_data() {
        let mut buffer = [0u8; 5];
        let mut bitstream_processing_function = bitstream_processing_function(&mut buffer);

        match bitstream_processing_function.process(BitstreamData { buffer: &[0xAB, 0xC0], number_of_bits: 12 }) {
            Ok(mut bitstream_processing) => assert!(bitstream_processing.next_bitstream_protocol_data_unit().is_none()),
            Err(bitstream_processing_function_error) => panic!("process failed: {:?}", bitstream_processing_function_error),
        }

        assert!(!bitstream_processing_function.is_empty());
        assert_eq!(bitstream_processing_function.release(), &[0x00, 0x0B, 0xAB, 0xCA, 0x55]);
        assert!(bitstream_processing_function.is_empty());
    }

    #[test]
    fn splits_bitstream_data_across_bitstream_protocol_data_units() {
        let mut buffer = [0u8; 5];
        let mut bitstream_processing_function = bitstream_processing_function(&mut buffer);

        match bitstream_processing_function.process(BitstreamData { buffer: &[0x12, 0x34, 0x56, 0x78], number_of_bits: 28 }) {
            Ok(mut bitstream_processing) => {
                assert_eq!(bitstream_processing.next_bitstream_protocol_data_unit(), Some(&[0x3F, 0xFF, 0x12, 0x34, 0x56][..]));
                assert!(bitstream_processing.next_bitstream_protocol_data_unit().is_none());
            },
            Err(bitstream_processing_function_error) => panic!("process failed: {:?}", bitstream_processing_function_error),
        }

        assert_eq!(bitstream_processing_function.release(), &[0x00, 0x03, 0x75, 0xAA, 0x55]);
    }

    #[test]
    fn generates_only_idle_data_bitstream_protocol_data_unit() {
        let mut buffer = [0u8; 5];
        let mut bitstream_processing_function = bitstream_processing_function(&mut buffer);

        assert_eq!(bitstream_processing_function.release(), &[0x3F, 0xFE, 0x55, 0xAA, 0x55]);
        assert_eq!(bitstream_processing_function.release(), &[0x3F, 0xFE, 0x55, 0xAA, 0x55]);
    }

    #[test]
    fn rejects_invalid_bitstream_data() {
        let mut buffer = [0u8; 5];
        let mut bitstream_processing_function = bitstream_processing_function(&mut buffer);

        assert!(matches!(bitstream_processing_function.process(BitstreamData { buffer: &[0xFF], number_of_bits: 9 }), Err(BitstreamProcessingFunctionError::InvalidNumberOfBits)));
        assert!(bitstream_processing_function.matches(&global_virtual_channel_identifier(1, 2)));
        assert!(!bitstream_processing_function.matches(&global_virtual_channel_identifier(1, 1)));
        assert_eq!(bitstream_processing_function.global_virtual_channel_identifier(), global_virtual_channel_identifier(1, 2));
    }

    #[test]
    fn rejects_invalid_construction() {
        assert!(matches!(BitstreamProcessingFunction::new(global_virtual_channel_identifier(1, 2), &IDLE_PATTERN, &mut [0u8; 2]), Err(BitstreamProcessingFunctionError::InvalidBitstreamProtocolDataUnitLength)));
        assert!(matches!(BitstreamProcessingFunction::new(global_virtual_channel_identifier(1, 2), &IDLE_PATTERN, &mut [0u8; 2050]), Err(BitstreamProcessingFunctionError::InvalidBitstreamProtocolDataUnitLength)));
        assert!(BitstreamProcessingFunction::new(global_virtual_channel_identifier(1, 2), &IDLE_PATTERN, &mut [0u8; 2049]).is_ok());
        assert!(matches!(BitstreamProcessingFunction::new(global_virtual_channel_identifier(1, 2), &[], &mut [0u8; 5]), Err(BitstreamProcessingFunctionError::InvalidIdlePattern)));
    }
}
