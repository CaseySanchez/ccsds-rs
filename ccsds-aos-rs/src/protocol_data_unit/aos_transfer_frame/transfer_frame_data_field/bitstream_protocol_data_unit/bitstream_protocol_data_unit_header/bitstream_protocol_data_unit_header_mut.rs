use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_DATA_POINTER_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::RESERVED_SPARE_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::RESERVED_SPARE_RESERVED;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BitstreamProtocolDataUnitHeaderError;

/// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
pub struct BitstreamProtocolDataUnitHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> BitstreamProtocolDataUnitHeaderMut<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4.3.1 Overview
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, BitstreamProtocolDataUnitHeaderError> {
        if buffer.len() != BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH {
            return Err(BitstreamProtocolDataUnitHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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

    /// CCSDS 732.0-B-5 - 4.1.4.3.2 Reserved Spare
    pub fn set_reserved_spare(&mut self, reserved_spare: u8) -> Result<(), BitstreamProtocolDataUnitHeaderError> {
        if reserved_spare > RESERVED_SPARE_MAXIMUM {
            return Err(BitstreamProtocolDataUnitHeaderError::InvalidReservedSpare);
        }

        self.buffer[0] &= !0b1100_0000;
        self.buffer[0] |= reserved_spare << 6;

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.3 Bitstream Data Pointer
    pub fn set_bitstream_data_pointer(&mut self, bitstream_data_pointer: u16) -> Result<(), BitstreamProtocolDataUnitHeaderError> {
        if bitstream_data_pointer > BITSTREAM_DATA_POINTER_MAXIMUM {
            return Err(BitstreamProtocolDataUnitHeaderError::InvalidBitstreamDataPointer);
        }

        self.buffer[0] &= !0b0011_1111;
        self.buffer[0] |= (bitstream_data_pointer >> 8) as u8;
        self.buffer[1] = bitstream_data_pointer as u8;

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3 Bitstream Protocol Data Unit
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_DATA_POINTER_NO_IDLE_DATA;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::BitstreamProtocolDataUnitHeaderError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::bitstream_protocol_data_unit_header::bitstream_protocol_data_unit_header_mut::BitstreamProtocolDataUnitHeaderMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0xFFu8; 2];

        let mut bitstream_protocol_data_unit_header = match BitstreamProtocolDataUnitHeaderMut::new(&mut buffer) {
            Ok(bitstream_protocol_data_unit_header) => bitstream_protocol_data_unit_header,
            Err(_) => panic!("invalid bitstream protocol data unit header"),
        };

        assert_eq!(bitstream_protocol_data_unit_header.set_reserved_spare(0b00), Ok(()));
        assert_eq!(bitstream_protocol_data_unit_header.set_bitstream_data_pointer(0x1234), Ok(()));
        assert_eq!(bitstream_protocol_data_unit_header.reserved_spare(), 0b00);
        assert_eq!(bitstream_protocol_data_unit_header.bitstream_data_pointer(), 0x1234);
        assert_eq!(bitstream_protocol_data_unit_header.validate(), Ok(()));
        assert_eq!(bitstream_protocol_data_unit_header.set_bitstream_data_pointer(BITSTREAM_DATA_POINTER_NO_IDLE_DATA), Ok(()));
        assert_eq!(buffer, [0x3F, 0xFF]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 2];

        let mut bitstream_protocol_data_unit_header = match BitstreamProtocolDataUnitHeaderMut::new(&mut buffer) {
            Ok(bitstream_protocol_data_unit_header) => bitstream_protocol_data_unit_header,
            Err(_) => panic!("invalid bitstream protocol data unit header"),
        };

        assert_eq!(bitstream_protocol_data_unit_header.set_reserved_spare(0b100), Err(BitstreamProtocolDataUnitHeaderError::InvalidReservedSpare));
        assert_eq!(bitstream_protocol_data_unit_header.set_bitstream_data_pointer(0x4000), Err(BitstreamProtocolDataUnitHeaderError::InvalidBitstreamDataPointer));
        assert_eq!(bitstream_protocol_data_unit_header.set_reserved_spare(0b01), Ok(()));
        assert_eq!(bitstream_protocol_data_unit_header.validate(), Err(BitstreamProtocolDataUnitHeaderError::InvalidReservedSpare));
        assert!(matches!(BitstreamProtocolDataUnitHeaderMut::new(&mut [0u8; 1]), Err(BitstreamProtocolDataUnitHeaderError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let mut bitstream_protocol_data_unit_header = match BitstreamProtocolDataUnitHeaderMut::new(&mut buffer) {
            Ok(bitstream_protocol_data_unit_header) => bitstream_protocol_data_unit_header,
            Err(bitstream_protocol_data_unit_header_error) => panic!("invalid bitstream protocol data unit header: {:?}", bitstream_protocol_data_unit_header_error),
        };

        assert_eq!(bitstream_protocol_data_unit_header.buffer(), &[0u8; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);

        bitstream_protocol_data_unit_header.buffer_mut().fill(0xFF);

        assert_eq!(bitstream_protocol_data_unit_header.buffer(), &[0xFF; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
        assert_eq!(buffer, [0xFF; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_bitstream_protocol_data_unit_header_mut() {
        let mut buffer = [0u8; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let octets = match BitstreamProtocolDataUnitHeaderMut::new(&mut buffer) {
            Ok(bitstream_protocol_data_unit_header) => bitstream_protocol_data_unit_header.into_buffer_mut(),
            Err(bitstream_protocol_data_unit_header_error) => panic!("invalid bitstream protocol data unit header: {:?}", bitstream_protocol_data_unit_header_error),
        };

        octets.copy_from_slice(&[0xFF; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);

        assert_eq!(buffer, [0xFF; BITSTREAM_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
    }
}
