pub use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::EncapsulatedDataFieldError;

use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::ENCAPSULATED_DATA_FIELD_MAXIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH;

/// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
pub struct EncapsulatedDataField<'a> {
    buffer: &'a [u8],
}

impl<'a> EncapsulatedDataField<'a> {
    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, EncapsulatedDataFieldError> {
        if !(ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH..=ENCAPSULATED_DATA_FIELD_MAXIMUM_LENGTH).contains(&(buffer.len() as u64)) {
            return Err(EncapsulatedDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH;
    use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::EncapsulatedDataFieldError;
    use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::encapsulated_data_field::EncapsulatedDataField;

    #[test]
    fn accepts_integral_number_of_octets() {
        let buffer = [0xDE, 0xAD];

        assert!(EncapsulatedDataField::new(&buffer).is_ok());
    }

    #[test]
    fn rejects_empty_buffer() {
        let buffer: [u8; 0] = [];

        assert_eq!(EncapsulatedDataField::new(&buffer).err(), Some(EncapsulatedDataFieldError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH as usize];

        let octets = match EncapsulatedDataField::new(&buffer) {
            Ok(encapsulated_data_field) => encapsulated_data_field.buffer(),
            Err(encapsulated_data_field_error) => panic!("invalid encapsulated data field: {:?}", encapsulated_data_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_encapsulated_data_field() {
        let buffer = [0xDE, 0xAD];

        let octets = match EncapsulatedDataField::new(&buffer) {
            Ok(encapsulated_data_field) => encapsulated_data_field.into_buffer(),
            Err(encapsulated_data_field_error) => panic!("invalid encapsulated data field: {:?}", encapsulated_data_field_error),
        };

        assert_eq!(octets, &[0xDE, 0xAD]);
    }
}
