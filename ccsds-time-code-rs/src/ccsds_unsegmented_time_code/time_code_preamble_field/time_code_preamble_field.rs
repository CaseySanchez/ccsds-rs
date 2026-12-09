use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::validate_time_code_preamble_field;
use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_octet;

pub use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
pub struct TimeCodePreambleField<'a> {
    pub buffer: &'a [u8],
}

impl<'a> TimeCodePreambleField<'a> {
    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if let Err(time_code_preamble_field_error) = validate_time_code_preamble_field(buffer) {
            return Err(time_code_preamble_field_error);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn time_code_preamble_field_extension(&self) -> TimeCodePreambleFieldExtension {
        time_code_preamble_field_octet(self.buffer, 0).time_code_preamble_field_extension()
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn time_code_identification(&self) -> TimeCodeIdentification {
        time_code_preamble_field_octet(self.buffer, 0).time_code_identification()
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn number_of_octets_of_the_basic_time_unit_minus_one(&self) -> u8 {
        (self.buffer[0] & 0b00001100) >> 2
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn number_of_octets_of_the_fractional_time_unit(&self) -> u8 {
        self.buffer[0] & 0b00000011
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn second_octet_time_code_preamble_field_extension(&self) -> Option<TimeCodePreambleFieldExtension> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return None;
        }

        Some(time_code_preamble_field_octet(self.buffer, 1).time_code_preamble_field_extension())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn number_of_additional_octets_of_the_basic_time(&self) -> Option<u8> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return None;
        }

        Some((self.buffer[1] & 0b01100000) >> 5)
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn number_of_additional_octets_of_the_fractional_time(&self) -> Option<u8> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return None;
        }

        Some((self.buffer[1] & 0b00011100) >> 2)
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn reserved_for_mission_definition(&self) -> Option<u8> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return None;
        }

        Some(self.buffer[1] & 0b00000011)
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn basic_time_unit_length(&self) -> usize {
        let mut basic_time_unit_length = self.number_of_octets_of_the_basic_time_unit_minus_one() as usize + 1;

        if let Some(number_of_additional_octets_of_the_basic_time) = self.number_of_additional_octets_of_the_basic_time() {
            basic_time_unit_length += number_of_additional_octets_of_the_basic_time as usize;
        }

        basic_time_unit_length
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn fractional_time_unit_length(&self) -> usize {
        let mut fractional_time_unit_length = self.number_of_octets_of_the_fractional_time_unit() as usize;

        if let Some(number_of_additional_octets_of_the_fractional_time) = self.number_of_additional_octets_of_the_fractional_time() {
            fractional_time_unit_length += number_of_additional_octets_of_the_fractional_time as usize;
        }

        fractional_time_unit_length
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodeIdentification;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

    fn time_code_preamble_field(buffer: &[u8]) -> TimeCodePreambleField<'_> {
        match TimeCodePreambleField::new(buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }
    }

    #[test]
    fn reads_first_octet() {
        let time_code_preamble_field = time_code_preamble_field(&[0b0001_1110]);

        assert_eq!(time_code_preamble_field.time_code_preamble_field_extension(), TimeCodePreambleFieldExtension::NotExtended);
        assert_eq!(time_code_preamble_field.time_code_identification(), TimeCodeIdentification::CcsdsUnsegmentedTimeCode1958January1Epoch);
        assert_eq!(time_code_preamble_field.number_of_octets_of_the_basic_time_unit_minus_one(), 0b11);
        assert_eq!(time_code_preamble_field.number_of_octets_of_the_fractional_time_unit(), 0b10);
        assert_eq!(time_code_preamble_field.second_octet_time_code_preamble_field_extension(), None);
        assert_eq!(time_code_preamble_field.number_of_additional_octets_of_the_basic_time(), None);
        assert_eq!(time_code_preamble_field.basic_time_unit_length(), 4);
        assert_eq!(time_code_preamble_field.fractional_time_unit_length(), 2);
    }

    #[test]
    fn reads_second_octet() {
        let time_code_preamble_field = time_code_preamble_field(&[0b1010_0001, 0b0101_1110]);

        assert_eq!(time_code_preamble_field.time_code_preamble_field_extension(), TimeCodePreambleFieldExtension::Extended);
        assert_eq!(time_code_preamble_field.time_code_identification(), TimeCodeIdentification::CcsdsUnsegmentedTimeCodeAgencyDefinedEpoch);
        assert_eq!(time_code_preamble_field.second_octet_time_code_preamble_field_extension(), Some(TimeCodePreambleFieldExtension::NotExtended));
        assert_eq!(time_code_preamble_field.number_of_additional_octets_of_the_basic_time(), Some(0b10));
        assert_eq!(time_code_preamble_field.number_of_additional_octets_of_the_fractional_time(), Some(0b111));
        assert_eq!(time_code_preamble_field.reserved_for_mission_definition(), Some(0b10));
        assert_eq!(time_code_preamble_field.basic_time_unit_length(), 3);
        assert_eq!(time_code_preamble_field.fractional_time_unit_length(), 8);
    }

    #[test]
    fn rejects_invalid_time_code_preamble_field() {
        assert_eq!(TimeCodePreambleField::new(&[]).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0b0100_0000]).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
        assert_eq!(TimeCodePreambleField::new(&[0b1001_0000]).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0b0001_0000, 0]).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0b1001_0000, 0b1000_0000]).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
        assert_eq!(TimeCodePreambleField::new(&[0b1001_0000, 0, 0]).err(), Some(TimeCodePreambleFieldError::InvalidLength));
    }
}
