use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MultiplexingProtocolDataUnitHeaderError;

/// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
pub struct MultiplexingProtocolDataUnitHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> MultiplexingProtocolDataUnitHeaderMut<'a> {
    /// CCSDS 732.0-B-5 - 4.1.4.2.1 Overview
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, MultiplexingProtocolDataUnitHeaderError> {
        if buffer.len() != MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH {
            return Err(MultiplexingProtocolDataUnitHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.2 First Header Pointer
    pub fn first_header_pointer(&self) -> u16 {
        let mut first_header_pointer = 0u16;

        first_header_pointer |= (self.buffer[0] as u16) << 8;
        first_header_pointer |= self.buffer[1] as u16;

        first_header_pointer
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2.2 First Header Pointer
    pub fn set_first_header_pointer(&mut self, first_header_pointer: u16) {
        self.buffer[0] = (first_header_pointer >> 8) as u8;
        self.buffer[1] = first_header_pointer as u8;
    }

    /// CCSDS 732.0-B-5 - 4.1.4.2 Multiplexing Protocol Data Unit
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::FIRST_HEADER_POINTER_ONLY_IDLE_DATA;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::MultiplexingProtocolDataUnitHeaderError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::multiplexing_protocol_data_unit_header::multiplexing_protocol_data_unit_header_mut::MultiplexingProtocolDataUnitHeaderMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 2];

        let mut multiplexing_protocol_data_unit_header = match MultiplexingProtocolDataUnitHeaderMut::new(&mut buffer) {
            Ok(multiplexing_protocol_data_unit_header) => multiplexing_protocol_data_unit_header,
            Err(_) => panic!("invalid multiplexing protocol data unit header"),
        };

        multiplexing_protocol_data_unit_header.set_first_header_pointer(FIRST_HEADER_POINTER_ONLY_IDLE_DATA);

        assert_eq!(multiplexing_protocol_data_unit_header.first_header_pointer(), FIRST_HEADER_POINTER_ONLY_IDLE_DATA);
        assert_eq!(buffer, [0xFF, 0xFE]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(MultiplexingProtocolDataUnitHeaderMut::new(&mut [0u8; 3]), Err(MultiplexingProtocolDataUnitHeaderError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let mut multiplexing_protocol_data_unit_header = match MultiplexingProtocolDataUnitHeaderMut::new(&mut buffer) {
            Ok(multiplexing_protocol_data_unit_header) => multiplexing_protocol_data_unit_header,
            Err(multiplexing_protocol_data_unit_header_error) => panic!("invalid multiplexing protocol data unit header: {:?}", multiplexing_protocol_data_unit_header_error),
        };

        assert_eq!(multiplexing_protocol_data_unit_header.buffer(), &[0u8; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);

        multiplexing_protocol_data_unit_header.buffer_mut().fill(0xFF);

        assert_eq!(multiplexing_protocol_data_unit_header.buffer(), &[0xFF; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
        assert_eq!(buffer, [0xFF; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_multiplexing_protocol_data_unit_header_mut() {
        let mut buffer = [0u8; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH];

        let octets = match MultiplexingProtocolDataUnitHeaderMut::new(&mut buffer) {
            Ok(multiplexing_protocol_data_unit_header) => multiplexing_protocol_data_unit_header.into_buffer_mut(),
            Err(multiplexing_protocol_data_unit_header_error) => panic!("invalid multiplexing protocol data unit header: {:?}", multiplexing_protocol_data_unit_header_error),
        };

        octets.copy_from_slice(&[0xFF; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);

        assert_eq!(buffer, [0xFF; MULTIPLEXING_PROTOCOL_DATA_UNIT_HEADER_LENGTH]);
    }
}
