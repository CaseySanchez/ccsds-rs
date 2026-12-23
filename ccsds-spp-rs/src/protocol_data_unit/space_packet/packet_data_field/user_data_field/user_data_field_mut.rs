pub use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::UserDataFieldError;

/// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
pub struct UserDataFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> UserDataFieldMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, UserDataFieldError> {
        if buffer.is_empty() {
            return Err(UserDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::user_data_field_mut::UserDataFieldError;
    use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::user_data_field_mut::UserDataFieldMut;

    #[test]
    fn accepts_integral_number_of_octets() {
        let mut buffer = [0xDE, 0xAD, 0xBE, 0xEF];

        assert!(UserDataFieldMut::new(&mut buffer).is_ok());
    }

    #[test]
    fn rejects_empty_buffer() {
        let mut buffer: [u8; 0] = [];

        assert_eq!(UserDataFieldMut::new(&mut buffer).err(), Some(UserDataFieldError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0xDE, 0xAD];

        let mut user_data_field = match UserDataFieldMut::new(&mut buffer) {
            Ok(user_data_field) => user_data_field,
            Err(user_data_field_error) => panic!("invalid user data field: {:?}", user_data_field_error),
        };

        assert_eq!(user_data_field.buffer(), &[0xDE, 0xAD]);

        user_data_field.buffer_mut().copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(user_data_field.buffer(), &[0xBE, 0xEF]);
        assert_eq!(buffer, [0xBE, 0xEF]);
    }

    #[test]
    fn into_buffer_mut_outlives_user_data_field_mut() {
        let mut buffer = [0xDE, 0xAD];

        let user_data_field = match UserDataFieldMut::new(&mut buffer) {
            Ok(user_data_field) => user_data_field,
            Err(user_data_field_error) => panic!("invalid user data field: {:?}", user_data_field_error),
        };

        user_data_field.into_buffer_mut().copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(buffer, [0xBE, 0xEF]);
    }
}
