pub use crate::protocol_data_unit::type_length_value_parameter::message_to_user::MessageToUserError;

use crate::protocol_data_unit::type_length_value_parameter::message_to_user::MESSAGE_TO_USER_MAXIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
pub struct MessageToUserMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> MessageToUserMut<'a> {
    /// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, MessageToUserError> {
        if buffer.len() > MESSAGE_TO_USER_MAXIMUM_LENGTH {
            return Err(MessageToUserError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::type_length_value_parameter::message_to_user::MessageToUserError;
    use crate::protocol_data_unit::type_length_value_parameter::message_to_user::message_to_user_mut::MessageToUserMut;

    const OCTETS: [u8; 2] = [0x01, 0x02];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let message_to_user = MessageToUserMut::new(&mut buffer).unwrap();

        assert_eq!(message_to_user.buffer(), &OCTETS);

    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(MessageToUserMut::new(&mut [0u8; 256]).err(), Some(MessageToUserError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 2];
        let mut message_to_user = MessageToUserMut::new(&mut buffer).unwrap();

        message_to_user.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(message_to_user.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = MessageToUserMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
