pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::TimeCodeFieldError;

/// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
pub struct TimeCodeField<'a> {
    buffer: &'a [u8],
}

impl<'a> TimeCodeField<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeCodeFieldError> {
        if buffer.is_empty() {
            return Err(TimeCodeFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::time_code_field::TimeCodeField;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::time_code_field::TimeCodeFieldError;

    #[test]
    fn accepts_integral_number_of_octets() {
        let buffer = [0x11, 0x22];

        assert!(TimeCodeField::new(&buffer).is_ok());
    }

    #[test]
    fn rejects_empty_buffer() {
        let buffer: [u8; 0] = [];

        assert_eq!(TimeCodeField::new(&buffer).err(), Some(TimeCodeFieldError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0x11, 0x22];

        let octets = match TimeCodeField::new(&buffer) {
            Ok(time_code_field) => time_code_field.buffer(),
            Err(time_code_field_error) => panic!("invalid time code field: {:?}", time_code_field_error),
        };

        assert_eq!(octets, &[0x11, 0x22]);
    }

    #[test]
    fn into_buffer_outlives_time_code_field() {
        let buffer = [0x11, 0x22];

        let octets = match TimeCodeField::new(&buffer) {
            Ok(time_code_field) => time_code_field.into_buffer(),
            Err(time_code_field_error) => panic!("invalid time code field: {:?}", time_code_field_error),
        };

        assert_eq!(octets, &[0x11, 0x22]);
    }
}
