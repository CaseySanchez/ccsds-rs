pub use crate::protocol_data_unit::type_length_value_object::TypeLengthValueObjectError;

use crate::protocol_data_unit::type_length_value_object::TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_object::type_length_value_object::TypeLengthValueObject;

/// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeLengthValueObjects<'a> {
    buffer: &'a [u8],
}

impl<'a> TypeLengthValueObjects<'a> {
    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer }
    }

    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }
}

impl<'a> Iterator for TypeLengthValueObjects<'a> {
    type Item = Result<TypeLengthValueObject<'a>, TypeLengthValueObjectError>;

    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    fn next(&mut self) -> Option<Self::Item> {
        if self.buffer.is_empty() {
            return None;
        }

        let type_length_value_object_length = match self.buffer.get(1) {
            Some(length) => TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + usize::from(*length),
            None => TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH,
        };

        match self.buffer.split_at_checked(type_length_value_object_length) {
            Some((type_length_value_object, buffer)) => {
                self.buffer = buffer;

                Some(TypeLengthValueObject::new(type_length_value_object))
            },
            None => {
                self.buffer = &[];

                Some(Err(TypeLengthValueObjectError::InvalidLength))
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::type_length_value_object::TypeLengthValueObjectError;
    use crate::protocol_data_unit::type_length_value_object::type_length_value_objects::TypeLengthValueObjects;

    #[test]
    fn iterates_over_consecutive_objects() {
        let mut type_length_value_objects = TypeLengthValueObjects::new(&[2, 1, 9, 5, 0]);

        assert_eq!(type_length_value_objects.buffer(), &[2, 1, 9, 5, 0]);
        assert_eq!(type_length_value_objects.next().unwrap().unwrap().value(), &[9]);
        assert_eq!(type_length_value_objects.next().unwrap().unwrap().type_field(), 5);
        assert!(type_length_value_objects.next().is_none());
    }

    #[test]
    fn reports_truncated_object_once() {
        for octets in [&[2u8][..], &[2, 2, 9][..]] {
            let mut type_length_value_objects = TypeLengthValueObjects::new(octets);

            assert_eq!(type_length_value_objects.next().unwrap().err(), Some(TypeLengthValueObjectError::InvalidLength));
            assert!(type_length_value_objects.next().is_none());
        }
    }
}
