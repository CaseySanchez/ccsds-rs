use crate::agency_defined_time_code::time_code_preamble_field::validate_time_code_preamble_field;
use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_octet;

pub use crate::agency_defined_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.6.2 P-Field
pub struct TimeCodePreambleField<'a> {
    pub buffer: &'a [u8],
}

impl<'a> TimeCodePreambleField<'a> {
    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if let Err(time_code_preamble_field_error) = validate_time_code_preamble_field(buffer) {
            return Err(time_code_preamble_field_error);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn time_code_preamble_field_extension(&self) -> TimeCodePreambleFieldExtension {
        time_code_preamble_field_octet(self.buffer, 0).time_code_preamble_field_extension()
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn time_code_identification(&self) -> TimeCodeIdentification {
        time_code_preamble_field_octet(self.buffer, 0).time_code_identification()
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn time_specification_field_length_minus_one(&self) -> u8 {
        self.buffer[0] & 0b00001111
    }

    /// CCSDS 301.0-B-4 - 3.6.2 P-Field
    pub fn time_specification_field_length(&self) -> usize {
        self.time_specification_field_length_minus_one() as usize + 1
    }
}

#[cfg(test)]
mod test {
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
        assert_eq!(TimeCodePreambleField::new(&[]).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0b1110_0000]).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
        assert_eq!(TimeCodePreambleField::new(&[0b0111_0000]).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
    }
}
