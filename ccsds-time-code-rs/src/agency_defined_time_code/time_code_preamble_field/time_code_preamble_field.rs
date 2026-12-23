use core::unreachable;

use crate::agency_defined_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;

pub use crate::agency_defined_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.6.2 P-Field
pub struct TimeCodePreambleField<'a> {
    buffer: &'a [u8],
}

impl<'a> TimeCodePreambleField<'a> {
    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::agency_defined_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;
    use crate::agency_defined_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::agency_defined_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodeIdentification;
    use crate::agency_defined_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;

    #[test]
    fn reads_each_field() {
        match TimeCodePreambleField::new(&[0b0110_1111]) {
            Ok(time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.time_code_identification(), TimeCodeIdentification::AgencyDefinedTimeCode);
                assert_eq!(time_code_preamble_field.time_specification_field_length_minus_one(), 15);
                assert_eq!(time_code_preamble_field.time_specification_field_length(), 16);
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }
    }

    #[test]
    fn rejects_invalid_time_code_preamble_field() {
        assert_eq!(TimeCodePreambleField::new(&[]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0b1110_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
        assert_eq!(TimeCodePreambleField::new(&[0b0111_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH];

        let octets = match TimeCodePreambleField::new(&buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field.buffer(),
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_time_code_preamble_field() {
        let buffer = [0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH];

        let octets = match TimeCodePreambleField::new(&buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field.into_buffer(),
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        assert_eq!(octets, &buffer);
    }
}
