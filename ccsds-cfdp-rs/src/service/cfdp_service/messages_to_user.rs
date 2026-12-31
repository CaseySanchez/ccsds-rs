use crate::protocol_data_unit::type_length_value_object::type_length_value_objects::TypeLengthValueObjects;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_MESSAGE_TO_USER;

/// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessagesToUser<'a> {
    type_length_value_objects: TypeLengthValueObjects<'a>,
}

impl<'a> MessagesToUser<'a> {
    /// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
    pub fn new(buffer: &'a [u8]) -> Self {
        Self {
            type_length_value_objects: TypeLengthValueObjects::new(buffer),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
    pub fn buffer(&self) -> &'a [u8] {
        self.type_length_value_objects.buffer()
    }
}

impl<'a> Iterator for MessagesToUser<'a> {
    type Item = &'a [u8];

    /// CCSDS 727.0-B-5 - 5.4.3 Message to User TLV
    fn next(&mut self) -> Option<Self::Item> {
        for type_length_value_object in self.type_length_value_objects.by_ref() {
            match type_length_value_object {
                Ok(type_length_value_object) if type_length_value_object.type_field() == TYPE_LENGTH_VALUE_PARAMETER_TYPE_MESSAGE_TO_USER => return Some(type_length_value_object.value()),
                _ => continue,
            }
        }

        None
    }
}

#[cfg(test)]
mod test {
    use crate::service::cfdp_service::messages_to_user::MessagesToUser;

    #[test]
    fn iterates_over_messages_only() {
        let mut messages_to_user = MessagesToUser::new(&[2, 1, 7, 0, 1, 9, 2, 0]);

        assert_eq!(messages_to_user.next(), Some(&[7u8][..]));
        assert_eq!(messages_to_user.next(), Some(&[][..]));
        assert_eq!(messages_to_user.next(), None);
        assert_eq!(MessagesToUser::new(&[2, 5, 0]).next(), None);
    }

    #[test]
    fn returns_the_octets_not_yet_iterated_over() {
        assert_eq!(MessagesToUser::new(&[2, 1, 7]).buffer(), &[2, 1, 7]);
    }
}
