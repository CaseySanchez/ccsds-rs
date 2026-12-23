pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::TimeCodeFieldError;

/// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
pub struct TimeCodeFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TimeCodeFieldMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TimeCodeFieldError> {
        if buffer.is_empty() {
            return Err(TimeCodeFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::time_code_field_mut::TimeCodeFieldError;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::time_code_field_mut::TimeCodeFieldMut;

    #[test]
    fn accepts_integral_number_of_octets() {
        let mut buffer = [0x11, 0x22];

        assert!(TimeCodeFieldMut::new(&mut buffer).is_ok());
    }

    #[test]
    fn rejects_empty_buffer() {
        let mut buffer: [u8; 0] = [];

        assert_eq!(TimeCodeFieldMut::new(&mut buffer).err(), Some(TimeCodeFieldError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0x11, 0x22];

        let mut time_code_field = match TimeCodeFieldMut::new(&mut buffer) {
            Ok(time_code_field) => time_code_field,
            Err(time_code_field_error) => panic!("invalid time code field: {:?}", time_code_field_error),
        };

        assert_eq!(time_code_field.buffer(), &[0x11, 0x22]);

        time_code_field.buffer_mut().copy_from_slice(&[0x33, 0x44]);

        assert_eq!(time_code_field.buffer(), &[0x33, 0x44]);
        assert_eq!(buffer, [0x33, 0x44]);
    }

    #[test]
    fn into_buffer_mut_outlives_time_code_field_mut() {
        let mut buffer = [0xDE, 0xAD];

        let time_code_field = match TimeCodeFieldMut::new(&mut buffer) {
            Ok(time_code_field) => time_code_field,
            Err(time_code_field_error) => panic!("invalid time code field: {:?}", time_code_field_error),
        };

        time_code_field.into_buffer_mut().copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(buffer, [0xBE, 0xEF]);
    }
}
