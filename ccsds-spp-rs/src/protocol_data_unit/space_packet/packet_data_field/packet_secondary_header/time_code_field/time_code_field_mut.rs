pub use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::TimeCodeFieldError;

/// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
pub struct TimeCodeFieldMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> TimeCodeFieldMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.2.2 Time Code Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TimeCodeFieldError> {
        if buffer.is_empty() {
            return Err(TimeCodeFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::time_code_field_mut::TimeCodeFieldMut;
    use crate::protocol_data_unit::space_packet::packet_data_field::packet_secondary_header::time_code_field::time_code_field_mut::TimeCodeFieldError;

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
}
