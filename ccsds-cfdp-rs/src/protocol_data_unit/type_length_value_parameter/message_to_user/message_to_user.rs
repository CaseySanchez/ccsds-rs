pub use crate::protocol_data_unit::type_length_value_parameter::message_to_user::MessageToUserError;

use crate::protocol_data_unit::type_length_value_parameter::message_to_user::MESSAGE_TO_USER_MAXIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
pub struct MessageToUser<'a> {
    buffer: &'a [u8],
}

impl<'a> MessageToUser<'a> {
    /// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
    pub fn new(buffer: &'a [u8]) -> Result<Self, MessageToUserError> {
        if buffer.len() > MESSAGE_TO_USER_MAXIMUM_LENGTH {
            return Err(MessageToUserError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::type_length_value_parameter::message_to_user::MessageToUserError;
    use crate::protocol_data_unit::type_length_value_parameter::message_to_user::message_to_user::MessageToUser;

    const OCTETS: [u8; 2] = [0x01, 0x02];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let message_to_user = MessageToUser::new(&buffer).unwrap();

        assert_eq!(message_to_user.buffer(), &OCTETS);

    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(MessageToUser::new(&[0u8; 256]).err(), Some(MessageToUserError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = MessageToUser::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
