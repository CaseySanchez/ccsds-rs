use core::unreachable;

use crate::agency_defined_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;
use crate::agency_defined_time_code::time_code_preamble_field::TIME_SPECIFICATION_FIELD_LENGTH_MINUS_ONE_MAXIMUM;

pub use crate::agency_defined_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.6.2 P-Field
pub struct TimeCodePreambleFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TimeCodePreambleFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn validate(&self) -> Result<(), TimeCodePreambleFieldError> {
        if self.time_code_preamble_field_extension() != TimeCodePreambleFieldExtension::NotExtended {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
        }

        if self.time_code_identification() != TimeCodeIdentification::AgencyDefinedTimeCode {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification);
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn time_code_preamble_field_extension(&self) -> TimeCodePreambleFieldExtension {
        let mut time_code_preamble_field_extension = 0u8;

        time_code_preamble_field_extension |= (self.buffer[0] & 0b10000000) >> 7;

        match TimeCodePreambleFieldExtension::try_from(time_code_preamble_field_extension) {
            Ok(time_code_preamble_field_extension) => time_code_preamble_field_extension,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn time_code_identification(&self) -> TimeCodeIdentification {
        let mut time_code_identification = 0u8;

        time_code_identification |= (self.buffer[0] & 0b01110000) >> 4;

        TimeCodeIdentification::from(time_code_identification)
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn time_specification_field_length_minus_one(&self) -> u8 {
        let mut time_specification_field_length_minus_one = 0u8;

        time_specification_field_length_minus_one |= self.buffer[0] & 0b00001111;

        time_specification_field_length_minus_one
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn time_specification_field_length(&self) -> usize {
        self.time_specification_field_length_minus_one() as usize + 1
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn set_time_code_preamble_field_extension(&mut self, time_code_preamble_field_extension: TimeCodePreambleFieldExtension) -> Result<(), TimeCodePreambleFieldError> {
        if time_code_preamble_field_extension != TimeCodePreambleFieldExtension::NotExtended {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
        }

        let time_code_preamble_field_extension = u8::from(time_code_preamble_field_extension);

        self.buffer[0] &= !0b10000000;
        self.buffer[0] |= (time_code_preamble_field_extension << 7) & 0b10000000;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn set_time_code_identification(&mut self, time_code_identification: TimeCodeIdentification) -> Result<(), TimeCodePreambleFieldError> {
        if time_code_identification != TimeCodeIdentification::AgencyDefinedTimeCode {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification);
        }

        let time_code_identification = u8::from(time_code_identification);

        self.buffer[0] &= !0b01110000;
        self.buffer[0] |= (time_code_identification << 4) & 0b01110000;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn set_time_specification_field_length_minus_one(&mut self, time_specification_field_length_minus_one: u8) -> Result<(), TimeCodePreambleFieldError> {
        if time_specification_field_length_minus_one > TIME_SPECIFICATION_FIELD_LENGTH_MINUS_ONE_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidTimeSpecificationFieldLengthMinusOne);
        }

        self.buffer[0] &= !0b00001111;
        self.buffer[0] |= time_specification_field_length_minus_one & 0b00001111;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::agency_defined_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;
    use crate::agency_defined_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::agency_defined_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
    use crate::agency_defined_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodeIdentification;
    use crate::agency_defined_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldExtension;
    use crate::agency_defined_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;

    #[test]
    fn writes_each_field_in_place() {
        let mut buffer = [0u8];

        match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(mut time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.set_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::NotExtended), Ok(()));
                assert_eq!(time_code_preamble_field.set_time_code_identification(TimeCodeIdentification::AgencyDefinedTimeCode), Ok(()));
                assert_eq!(time_code_preamble_field.set_time_specification_field_length_minus_one(3), Ok(()));
                assert_eq!(time_code_preamble_field.time_specification_field_length(), 4);
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }

        assert_eq!(buffer, [0b0110_0011]);
        assert!(TimeCodePreambleField::new(&buffer).is_ok());
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8];

        match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(mut time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.set_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::Extended), Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
                assert_eq!(time_code_preamble_field.set_time_code_identification(TimeCodeIdentification::Reserved(0b111)), Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
                assert_eq!(time_code_preamble_field.set_time_specification_field_length_minus_one(16), Err(TimeCodePreambleFieldError::InvalidTimeSpecificationFieldLengthMinusOne));
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }
    }

    #[test]
    fn rejects_invalid_time_code_preamble_field_through_mutable_view() {
        assert_eq!(TimeCodePreambleFieldMut::new(&mut []).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0b1110_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0b0111_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TIME_CODE_PREAMBLE_FIELD_LENGTH];

        let mut time_code_preamble_field = match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        assert_eq!(time_code_preamble_field.buffer(), &[0u8; TIME_CODE_PREAMBLE_FIELD_LENGTH]);

        time_code_preamble_field.buffer_mut().fill(0xFF);

        assert_eq!(time_code_preamble_field.buffer(), &[0xFF; TIME_CODE_PREAMBLE_FIELD_LENGTH]);
        assert_eq!(buffer, [0xFF; TIME_CODE_PREAMBLE_FIELD_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_time_code_preamble_field_mut() {
        let mut buffer = [0u8; TIME_CODE_PREAMBLE_FIELD_LENGTH];

        let octets = match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field.into_buffer_mut(),
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        octets.copy_from_slice(&[0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH]);

        assert_eq!(buffer, [0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH]);
    }
}
