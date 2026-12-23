pub use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::UserDataFieldError;

/// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
pub struct UserDataField<'a> {
    buffer: &'a [u8],
}

impl<'a> UserDataField<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, UserDataFieldError> {
        if buffer.is_empty() {
            return Err(UserDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::user_data_field::UserDataField;
    use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::user_data_field::UserDataFieldError;

    #[test]
    fn accepts_integral_number_of_octets() {
        let buffer = [0xDE, 0xAD, 0xBE, 0xEF];

        assert!(UserDataField::new(&buffer).is_ok());
    }

    #[test]
    fn rejects_empty_buffer() {
        let buffer: [u8; 0] = [];

        assert_eq!(UserDataField::new(&buffer).err(), Some(UserDataFieldError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xDE, 0xAD];

        let octets = match UserDataField::new(&buffer) {
            Ok(user_data_field) => user_data_field.buffer(),
            Err(user_data_field_error) => panic!("invalid user data field: {:?}", user_data_field_error),
        };

        assert_eq!(octets, &[0xDE, 0xAD]);
    }

    #[test]
    fn into_buffer_outlives_user_data_field() {
        let buffer = [0xDE, 0xAD];

        let octets = match UserDataField::new(&buffer) {
            Ok(user_data_field) => user_data_field.into_buffer(),
            Err(user_data_field_error) => panic!("invalid user data field: {:?}", user_data_field_error),
        };

        assert_eq!(octets, &[0xDE, 0xAD]);
    }
}
