use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::RESERVED_SPARE_RESERVED;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BitstreamProtocolDataUnitHeaderError;

/// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
pub struct BitstreamProtocolDataUnitHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> BitstreamProtocolDataUnitHeader<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4.3.1 Overview
    pub fn new(buffer: &'a [u8]) -> Result<Self, BitstreamProtocolDataUnitHeaderError> {
        if buffer.len() != BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH {
            return Err(BitstreamProtocolDataUnitHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
    pub fn validate(&self) -> Result<(), BitstreamProtocolDataUnitHeaderError> {
        if self.reserved_spare() != RESERVED_SPARE_RESERVED {
            return Err(BitstreamProtocolDataUnitHeaderError::InvalidReservedSpare);
        }

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.2 Reserved Spare
    pub fn reserved_spare(&self) -> u8 {
        let mut reserved_spare = 0u8;

        reserved_spare |= (self.buffer[0] & 0b1100_0000) >> 6;

        reserved_spare
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.3 Bitstream Data Pointer
    pub fn bitstream_data_pointer(&self) -> u16 {
        let mut bitstream_data_pointer = 0u16;

        bitstream_data_pointer |= ((self.buffer[0] & 0b0011_1111) as u16) << 8;
        bitstream_data_pointer |= self.buffer[1] as u16;

        bitstream_data_pointer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_DATA_POINTER_ONLY_IDLE_DATA;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BitstreamProtocolDataUnitHeaderError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::bitstream_protocol_data_unit_header::BitstreamProtocolDataUnitHeader;

    #[test]
    fn decodes_fields() {
        for (buffer, reserved_spare, bitstream_data_pointer, validation) in [([0x00, 0x05], 0u8, 5u16, Ok(())), ([0x3F, 0xFE], 0, BITSTREAM_DATA_POINTER_ONLY_IDLE_DATA, Ok(())), ([0x80, 0x00], 0b10, 0, Err(BitstreamProtocolDataUnitHeaderError::InvalidReservedSpare))] {
            match BitstreamProtocolDataUnitHeader::new(&buffer) {
                Ok(bitstream_protocol_data_unit_header) => {
                    assert_eq!(bitstream_protocol_data_unit_header.reserved_spare(), reserved_spare);
                    assert_eq!(bitstream_protocol_data_unit_header.bitstream_data_pointer(), bitstream_data_pointer);
                    assert_eq!(bitstream_protocol_data_unit_header.validate(), validation);
                },
                Err(_) => panic!("invalid bitstream protocol data unit header"),
            }
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(BitstreamProtocolDataUnitHeader::new(&[0u8; 3]), Err(BitstreamProtocolDataUnitHeaderError::InvalidLength)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let octets = match BitstreamProtocolDataUnitHeader::new(&buffer) {
            Ok(bitstream_protocol_data_unit_header) => bitstream_protocol_data_unit_header.buffer(),
            Err(bitstream_protocol_data_unit_header_error) => panic!("invalid bitstream protocol data unit header: {:?}", bitstream_protocol_data_unit_header_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_bitstream_protocol_data_unit_header() {
        let buffer = [0xFFu8; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let octets = match BitstreamProtocolDataUnitHeader::new(&buffer) {
            Ok(bitstream_protocol_data_unit_header) => bitstream_protocol_data_unit_header.into_buffer(),
            Err(bitstream_protocol_data_unit_header_error) => panic!("invalid bitstream protocol data unit header: {:?}", bitstream_protocol_data_unit_header_error),
        };

        assert_eq!(octets, &buffer);
    }
}
