use core::unreachable;

use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM;

pub use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
pub struct TimeCodePreambleField<'a> {
    buffer: &'a [u8],
}

impl<'a> TimeCodePreambleField<'a> {
    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn new(buffer: &'a [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if !(TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM..=TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM).contains(&buffer.len()) {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn validate(&self) -> Result<(), TimeCodePreambleFieldError> {
        match self.time_code_identification() {
            TimeCodeIdentification::CcsdsUnsegmentedTimeCode1958January1Epoch => (),
            TimeCodeIdentification::CcsdsUnsegmentedTimeCodeAgencyDefinedEpoch => (),
            _ => return Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification),
        }

        let time_code_preamble_field_length = match self.time_code_preamble_field_extension() {
            TimeCodePreambleFieldExtension::NotExtended => TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM,
            TimeCodePreambleFieldExtension::Extended => TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM,
        };

        if time_code_preamble_field_length != self.buffer.len() {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        if let Some(second_octet_time_code_preamble_field_extension) = self.second_octet_time_code_preamble_field_extension()
            && second_octet_time_code_preamble_field_extension != TimeCodePreambleFieldExtension::NotExtended
        {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn time_code_preamble_field_extension(&self) -> TimeCodePreambleFieldExtension {
        let mut time_code_preamble_field_extension = 0u8;

        time_code_preamble_field_extension |= (self.buffer[0] & 0b10000000) >> 7;

        match TimeCodePreambleFieldExtension::try_from(time_code_preamble_field_extension) {
            Ok(time_code_preamble_field_extension) => time_code_preamble_field_extension,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn time_code_identification(&self) -> TimeCodeIdentification {
        let mut time_code_identification = 0u8;

        time_code_identification |= (self.buffer[0] & 0b01110000) >> 4;

        TimeCodeIdentification::from(time_code_identification)
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn number_of_octets_of_the_basic_time_unit_minus_one(&self) -> u8 {
        let mut number_of_octets_of_the_basic_time_unit_minus_one = 0u8;

        number_of_octets_of_the_basic_time_unit_minus_one |= (self.buffer[0] & 0b00001100) >> 2;

        number_of_octets_of_the_basic_time_unit_minus_one
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn number_of_octets_of_the_fractional_time_unit(&self) -> u8 {
        let mut number_of_octets_of_the_fractional_time_unit = 0u8;

        number_of_octets_of_the_fractional_time_unit |= self.buffer[0] & 0b00000011;

        number_of_octets_of_the_fractional_time_unit
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn second_octet_time_code_preamble_field_extension(&self) -> Option<TimeCodePreambleFieldExtension> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return None;
        }

        let mut time_code_preamble_field_extension = 0u8;

        time_code_preamble_field_extension |= (self.buffer[1] & 0b10000000) >> 7;

        match TimeCodePreambleFieldExtension::try_from(time_code_preamble_field_extension) {
            Ok(time_code_preamble_field_extension) => Some(time_code_preamble_field_extension),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn number_of_additional_octets_of_the_basic_time(&self) -> Option<u8> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return None;
        }

        let mut number_of_additional_octets_of_the_basic_time = 0u8;

        number_of_additional_octets_of_the_basic_time |= (self.buffer[1] & 0b01100000) >> 5;

        Some(number_of_additional_octets_of_the_basic_time)
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn number_of_additional_octets_of_the_fractional_time(&self) -> Option<u8> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return None;
        }

        let mut number_of_additional_octets_of_the_fractional_time = 0u8;

        number_of_additional_octets_of_the_fractional_time |= (self.buffer[1] & 0b00011100) >> 2;

        Some(number_of_additional_octets_of_the_fractional_time)
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn reserved_for_mission_definition(&self) -> Option<u8> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return None;
        }

        let mut reserved_for_mission_definition = 0u8;

        reserved_for_mission_definition |= self.buffer[1] & 0b00000011;

        Some(reserved_for_mission_definition)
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

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM;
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
        assert_eq!(TimeCodePreambleField::new(&[]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0b0100_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
        assert_eq!(TimeCodePreambleField::new(&[0b1001_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0b0001_0000, 0]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleField::new(&[0b1001_0000, 0b1000_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
        assert_eq!(TimeCodePreambleField::new(&[0b1001_0000, 0, 0]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM];

        let octets = match TimeCodePreambleField::new(&buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field.buffer(),
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_time_code_preamble_field() {
        let buffer = [0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM];

        let octets = match TimeCodePreambleField::new(&buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field.into_buffer(),
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        assert_eq!(octets, &buffer);
    }
}
