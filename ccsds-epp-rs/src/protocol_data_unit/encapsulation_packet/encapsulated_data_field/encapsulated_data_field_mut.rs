pub use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::EncapsulatedDataFieldError;

use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::ENCAPSULATED_DATA_FIELD_MAXIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH;

/// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
pub struct EncapsulatedDataFieldMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> EncapsulatedDataFieldMut<'a> {
    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, EncapsulatedDataFieldError> {
        if !(ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH..=ENCAPSULATED_DATA_FIELD_MAXIMUM_LENGTH).contains(&(buffer.len() as u64)) {
            return Err(EncapsulatedDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::EncapsulatedDataFieldError;
    use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::encapsulated_data_field_mut::EncapsulatedDataFieldMut;

    #[test]
    fn accepts_integral_number_of_octets() {
        let mut buffer = [0xDE, 0xAD];

        assert!(EncapsulatedDataFieldMut::new(&mut buffer).is_ok());
    }

    #[test]
    fn rejects_empty_buffer() {
        let mut buffer: [u8; 0] = [];

        assert_eq!(EncapsulatedDataFieldMut::new(&mut buffer).err(), Some(EncapsulatedDataFieldError::InvalidLength));
    }
}
