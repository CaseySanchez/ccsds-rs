pub use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::UserDataFieldError;

/// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
pub struct UserDataFieldMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> UserDataFieldMut<'a> {
    /// CCSDS 133.0-B-2 - 4.1.4.3 User Data Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, UserDataFieldError> {
        if buffer.is_empty() {
            return Err(UserDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::user_data_field_mut::UserDataFieldMut;
    use crate::protocol_data_unit::space_packet::packet_data_field::user_data_field::user_data_field_mut::UserDataFieldError;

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
}
