use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BITSTREAM_DATA_ZONE_LENGTH_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BitstreamProtocolDataUnitError;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::bitstream_protocol_data_unit_header::BitstreamProtocolDataUnitHeader;

/// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
pub struct BitstreamProtocolDataUnit<'a> {
    pub buffer: &'a [u8],
}

impl<'a> BitstreamProtocolDataUnit<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4.3.1 Overview
    pub fn new(buffer: &'a [u8]) -> Result<Self, BitstreamProtocolDataUnitError> {
        if buffer.len() < BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH || buffer.len() > BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH + BITSTREAM_DATA_ZONE_LENGTH_MAXIMUM {
            return Err(BitstreamProtocolDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
    pub fn validate(&self) -> Result<(), BitstreamProtocolDataUnitError> {
        if let Err(bitstream_protocol_data_unit_header_error) = self.bitstream_protocol_data_unit_header().validate() {
            return Err(BitstreamProtocolDataUnitError::BitstreamProtocolDataUnitHeaderError(bitstream_protocol_data_unit_header_error));
        }

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.1 Overview
    pub fn bitstream_protocol_data_unit_header(&self) -> BitstreamProtocolDataUnitHeader<'_> {
        let bitstream_protocol_data_unit_header_start = 0usize;
        let bitstream_protocol_data_unit_header_end = bitstream_protocol_data_unit_header_start + BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        BitstreamProtocolDataUnitHeader { buffer: &self.buffer[bitstream_protocol_data_unit_header_start..bitstream_protocol_data_unit_header_end] }
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
    pub fn bitstream_data_zone(&self) -> &[u8] {
        let bitstream_data_zone_start = BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

        &self.buffer[bitstream_data_zone_start..]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BitstreamProtocolDataUnitError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BitstreamProtocolDataUnitHeaderError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit::BitstreamProtocolDataUnit;

    #[test]
    fn decodes_fields() {
        let buffer = [0x00, 0x03, 0xF0];

        match BitstreamProtocolDataUnit::new(&buffer) {
            Ok(bitstream_protocol_data_unit) => {
                assert_eq!(bitstream_protocol_data_unit.bitstream_protocol_data_unit_header().bitstream_data_pointer(), 3);
                assert_eq!(bitstream_protocol_data_unit.bitstream_data_zone(), &[0xF0]);
                assert_eq!(bitstream_protocol_data_unit.validate(), Ok(()));
            },
            Err(_) => panic!("invalid bitstream protocol data unit"),
        }
    }

    #[test]
    fn validates_reserved_spare() {
        match BitstreamProtocolDataUnit::new(&[0x40, 0x00, 0x00]) {
            Ok(bitstream_protocol_data_unit) => assert_eq!(bitstream_protocol_data_unit.validate(), Err(BitstreamProtocolDataUnitError::BitstreamProtocolDataUnitHeaderError(BitstreamProtocolDataUnitHeaderError::InvalidReservedSpare))),
            Err(_) => panic!("invalid bitstream protocol data unit"),
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert!(matches!(BitstreamProtocolDataUnit::new(&[0u8; 1]), Err(BitstreamProtocolDataUnitError::InvalidLength)));
        assert!(BitstreamProtocolDataUnit::new(&[0u8; 2049]).is_ok());
        assert!(matches!(BitstreamProtocolDataUnit::new(&[0u8; 2050]), Err(BitstreamProtocolDataUnitError::InvalidLength)));
    }
}
