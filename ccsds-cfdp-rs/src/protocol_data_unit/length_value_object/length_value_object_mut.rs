pub use crate::protocol_data_unit::length_value_object::LengthValueObjectError;

use crate::protocol_data_unit::length_value_object::LENGTH_VALUE_OBJECT_MAXIMUM_LENGTH;
use crate::protocol_data_unit::length_value_object::LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 5.1.8 LV Object Format
pub struct LengthValueObjectMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> LengthValueObjectMut<'a> {
    /// CCSDS 727.0-B-5 - 5.1.8 LV Object Format
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, LengthValueObjectError> {
        if buffer.len() < LENGTH_VALUE_OBJECT_MINIMUM_LENGTH || buffer.len() > LENGTH_VALUE_OBJECT_MAXIMUM_LENGTH {
            return Err(LengthValueObjectError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.1.8 LV Object Format
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.8 LV Object Format
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.8 LV Object Format
    pub fn validate(&self) -> Result<(), LengthValueObjectError> {
        if usize::from(self.length()) != self.buffer.len() - LENGTH_VALUE_OBJECT_MINIMUM_LENGTH {
            return Err(LengthValueObjectError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.1.8 LV Object Format
    pub fn length(&self) -> u8 {
        let mut length = 0u8;

        length |= self.buffer[0];

        length
    }

    /// CCSDS 727.0-B-5 - 5.1.8 LV Object Format
    pub fn set_length(&mut self, length: u8) {
        self.buffer[0] = length;
    }

    /// CCSDS 727.0-B-5 - 5.1.8 LV Object Format
    pub fn value(&self) -> &'_ [u8] {
        &self.buffer[LENGTH_VALUE_OBJECT_MINIMUM_LENGTH..]
    }

    /// CCSDS 727.0-B-5 - 5.1.8 LV Object Format
    pub fn value_mut(&mut self) -> &mut [u8] {
        &mut self.buffer[LENGTH_VALUE_OBJECT_MINIMUM_LENGTH..]
    }

    /// CCSDS 727.0-B-5 - 5.1.8 LV Object Format
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::length_value_object::LengthValueObjectError;
    use crate::protocol_data_unit::length_value_object::length_value_object_mut::LengthValueObjectMut;

    const OCTETS: [u8; 4] = [0x03, 0x61, 0x62, 0x63];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let length_value_object = LengthValueObjectMut::new(&mut buffer).unwrap();

        assert_eq!(length_value_object.buffer(), &OCTETS);
        assert_eq!(length_value_object.length(), 3);
        assert_eq!(length_value_object.value(), b"abc");
        assert_eq!(length_value_object.validate(), Ok(()));
    }

    #[test]
    fn rejects_length_mismatch() {
        assert_eq!(LengthValueObjectMut::new(&mut [2, 0x61]).unwrap().validate(), Err(LengthValueObjectError::LengthMismatch));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(LengthValueObjectMut::new(&mut [0u8; 0]).err(), Some(LengthValueObjectError::InvalidLength));
        assert_eq!(LengthValueObjectMut::new(&mut [0u8; 257]).err(), Some(LengthValueObjectError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 4];
        let mut length_value_object = LengthValueObjectMut::new(&mut buffer).unwrap();

        length_value_object.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(length_value_object.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 4];
        let mut length_value_object = LengthValueObjectMut::new(&mut buffer).unwrap();

        length_value_object.set_length(3);
        length_value_object.value_mut().copy_from_slice(b"abc");
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = LengthValueObjectMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
