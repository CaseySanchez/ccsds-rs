pub use crate::protocol_data_unit::type_length_value_object::TypeLengthValueObjectError;

use crate::protocol_data_unit::type_length_value_object::TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_object::type_length_value_object_mut::TypeLengthValueObjectMut;

/// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
pub struct TypeLengthValueObjectsMut<'a> {
    buffer: &'a mut [u8],
    length: usize,
}

impl<'a> TypeLengthValueObjectsMut<'a> {
    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self { buffer, length: 0 }
    }

    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn length(&self) -> usize {
        self.length
    }

    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn push(&mut self, type_field: u8, value: &[u8]) -> Result<(), TypeLengthValueObjectError> {
        let length = match u8::try_from(value.len()) {
            Ok(length) => length,
            Err(_) => return Err(TypeLengthValueObjectError::InvalidLength),
        };

        let type_length_value_object_start = self.length;
        let type_length_value_object_end = type_length_value_object_start + TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + value.len();

        let type_length_value_object_buffer = match self.buffer.get_mut(type_length_value_object_start..type_length_value_object_end) {
            Some(type_length_value_object_buffer) => type_length_value_object_buffer,
            None => return Err(TypeLengthValueObjectError::InvalidLength),
        };

        let mut type_length_value_object = match TypeLengthValueObjectMut::new(type_length_value_object_buffer) {
            Ok(type_length_value_object) => type_length_value_object,
            Err(type_length_value_object_error) => return Err(type_length_value_object_error),
        };

        type_length_value_object.set_type_field(type_field);
        type_length_value_object.set_length(length);
        type_length_value_object.value_mut().copy_from_slice(value);

        self.length = type_length_value_object_end;

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::type_length_value_object::TypeLengthValueObjectError;
    use crate::protocol_data_unit::type_length_value_object::type_length_value_objects_mut::TypeLengthValueObjectsMut;

    #[test]
    fn writes_consecutive_objects() {
        let mut buffer = [0u8; 6];
        let mut type_length_value_objects = TypeLengthValueObjectsMut::new(&mut buffer);

        assert_eq!(type_length_value_objects.push(2, &[9]), Ok(()));
        assert_eq!(type_length_value_objects.push(5, &[]), Ok(()));
        assert_eq!(type_length_value_objects.length(), 5);
        assert_eq!(type_length_value_objects.push(5, &[]), Err(TypeLengthValueObjectError::InvalidLength));
        assert_eq!(type_length_value_objects.length(), 5);
        assert_eq!(buffer, [2, 1, 9, 5, 0, 0]);
    }

    #[test]
    fn rejects_value_exceeding_length_field() {
        assert_eq!(TypeLengthValueObjectsMut::new(&mut [0u8; 300]).push(2, &[0; 256]), Err(TypeLengthValueObjectError::InvalidLength));
    }
}
