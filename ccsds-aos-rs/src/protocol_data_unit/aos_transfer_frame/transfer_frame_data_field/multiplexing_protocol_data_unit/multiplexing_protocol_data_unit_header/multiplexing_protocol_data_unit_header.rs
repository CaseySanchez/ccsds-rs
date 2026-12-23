use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MultiplexingProtocolDataUnitHeaderError;

/// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
pub struct MultiplexingProtocolDataUnitHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> MultiplexingProtocolDataUnitHeader<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
    pub fn new(buffer: &'a [u8]) -> Result<Self, MultiplexingProtocolDataUnitHeaderError> {
        if buffer.len() != MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH {
            return Err(MultiplexingProtocolDataUnitHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.2 First Header Pointer
    pub fn first_header_pointer(&self) -> u16 {
        let mut first_header_pointer = 0u16;

        first_header_pointer |= (self.buffer[0] as u16) << 8;
        first_header_pointer |= self.buffer[1] as u16;

        first_header_pointer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::FIRST_HEADER_POINTER_NO_PACKET_START;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MultiplexingProtocolDataUnitHeaderError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::multiplexing_protocol_data_unit_header::MultiplexingProtocolDataUnitHeader;

    #[test]
    fn decodes_fields() {
        for (buffer, first_header_pointer) in [([0x00, 0x00], 0u16), ([0x12, 0x34], 0x1234), ([0xFF, 0xFF], FIRST_HEADER_POINTER_NO_PACKET_START)] {
            match MultiplexingProtocolDataUnitHeader::new(&buffer) {
                Ok(multiplexing_protocol_data_unit_header) => assert_eq!(multiplexing_protocol_data_unit_header.first_header_pointer(), first_header_pointer),
                Err(_) => panic!("invalid multiplexing protocol data unit header"),
            }
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(MultiplexingProtocolDataUnitHeader::new(&[0u8; 1]), Err(MultiplexingProtocolDataUnitHeaderError::InvalidLength)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let octets = match MultiplexingProtocolDataUnitHeader::new(&buffer) {
            Ok(multiplexing_protocol_data_unit_header) => multiplexing_protocol_data_unit_header.buffer(),
            Err(multiplexing_protocol_data_unit_header_error) => panic!("invalid multiplexing protocol data unit header: {:?}", multiplexing_protocol_data_unit_header_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_multiplexing_protocol_data_unit_header() {
        let buffer = [0xFFu8; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let octets = match MultiplexingProtocolDataUnitHeader::new(&buffer) {
            Ok(multiplexing_protocol_data_unit_header) => multiplexing_protocol_data_unit_header.into_buffer(),
            Err(multiplexing_protocol_data_unit_header_error) => panic!("invalid multiplexing protocol data unit header: {:?}", multiplexing_protocol_data_unit_header_error),
        };

        assert_eq!(octets, &buffer);
    }
}
