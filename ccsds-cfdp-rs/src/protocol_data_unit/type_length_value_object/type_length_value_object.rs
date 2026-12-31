pub use crate::protocol_data_unit::type_length_value_object::TypeLengthValueObjectError;

use crate::protocol_data_unit::type_length_value_object::TYPE_LENGTH_VALUE_OBJECT_MAXIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_object::TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
pub struct TypeLengthValueObject<'a> {
    buffer: &'a [u8],
}

impl<'a> TypeLengthValueObject<'a> {
    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn new(buffer: &'a [u8]) -> Result<Self, TypeLengthValueObjectError> {
        if buffer.len() < TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH || buffer.len() > TYPE_LENGTH_VALUE_OBJECT_MAXIMUM_LENGTH {
            return Err(TypeLengthValueObjectError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn validate(&self) -> Result<(), TypeLengthValueObjectError> {
        if usize::from(self.length()) != self.buffer.len() - TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH {
            return Err(TypeLengthValueObjectError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn type_field(&self) -> u8 {
        let mut type_field = 0u8;

        type_field |= self.buffer[0];

        type_field
    }

    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn length(&self) -> u8 {
        let mut length = 0u8;

        length |= self.buffer[1];

        length
    }

    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn value(&self) -> &'a [u8] {
        &self.buffer[TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH..]
    }

    /// CCSDS 727.0-B-5 - 5.1.9 TLV Object Format
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::type_length_value_object::TypeLengthValueObjectError;
    use crate::protocol_data_unit::type_length_value_object::type_length_value_object::TypeLengthValueObject;

    const OCTETS: [u8; 5] = [0x02, 0x03, 0x61, 0x62, 0x63];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let type_length_value_object = TypeLengthValueObject::new(&buffer).unwrap();

        assert_eq!(type_length_value_object.buffer(), &OCTETS);
        assert_eq!(type_length_value_object.type_field(), 2);
        assert_eq!(type_length_value_object.length(), 3);
        assert_eq!(type_length_value_object.value(), b"abc");
        assert_eq!(type_length_value_object.validate(), Ok(()));
    }

    #[test]
    fn rejects_length_mismatch() {
        assert_eq!(TypeLengthValueObject::new(&[0, 2, 0x61]).unwrap().validate(), Err(TypeLengthValueObjectError::LengthMismatch));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(TypeLengthValueObject::new(&[0u8; 0]).err(), Some(TypeLengthValueObjectError::InvalidLength));
        assert_eq!(TypeLengthValueObject::new(&[0u8; 1]).err(), Some(TypeLengthValueObjectError::InvalidLength));
        assert_eq!(TypeLengthValueObject::new(&[0u8; 258]).err(), Some(TypeLengthValueObjectError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = TypeLengthValueObject::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
