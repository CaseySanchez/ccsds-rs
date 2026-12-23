pub use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::EncapsulatedDataFieldError;

use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::ENCAPSULATED_DATA_FIELD_MAXIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH;

/// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
pub struct EncapsulatedDataFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> EncapsulatedDataFieldMut<'a> {
    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, EncapsulatedDataFieldError> {
        if !(ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH..=ENCAPSULATED_DATA_FIELD_MAXIMUM_LENGTH).contains(&(buffer.len() as u64)) {
            return Err(EncapsulatedDataFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH;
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

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH as usize];

        let mut encapsulated_data_field = match EncapsulatedDataFieldMut::new(&mut buffer) {
            Ok(encapsulated_data_field) => encapsulated_data_field,
            Err(encapsulated_data_field_error) => panic!("invalid encapsulated data field: {:?}", encapsulated_data_field_error),
        };

        assert_eq!(encapsulated_data_field.buffer(), &[0u8; ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH as usize]);

        encapsulated_data_field.buffer_mut().fill(0xFF);

        assert_eq!(encapsulated_data_field.buffer(), &[0xFF; ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH as usize]);
        assert_eq!(buffer, [0xFF; ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH as usize]);
    }

    #[test]
    fn into_buffer_mut_outlives_encapsulated_data_field_mut() {
        let mut buffer = [0u8; 2];

        let octets = match EncapsulatedDataFieldMut::new(&mut buffer) {
            Ok(encapsulated_data_field) => encapsulated_data_field.into_buffer_mut(),
            Err(encapsulated_data_field_error) => panic!("invalid encapsulated data field: {:?}", encapsulated_data_field_error),
        };

        octets.copy_from_slice(&[0xBE, 0xEF]);

        assert_eq!(buffer, [0xBE, 0xEF]);
    }
}
