use core::unreachable;

use crate::ccsds_unsegmented_time_code::time_code_preamble_field::NUMBER_OF_ADDITIONAL_OCTETS_OF_THE_BASIC_TIME_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::NUMBER_OF_ADDITIONAL_OCTETS_OF_THE_FRACTIONAL_TIME_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::NUMBER_OF_OCTETS_OF_THE_BASIC_TIME_UNIT_MINUS_ONE_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::NUMBER_OF_OCTETS_OF_THE_FRACTIONAL_TIME_UNIT_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::RESERVED_FOR_MISSION_DEFINITION_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM;

pub use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
pub struct TimeCodePreambleFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TimeCodePreambleFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TimeCodePreambleFieldError> {
        if !(TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM..=TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM).contains(&buffer.len()) {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_time_code_preamble_field_extension(&mut self, time_code_preamble_field_extension: TimeCodePreambleFieldExtension) -> Result<(), TimeCodePreambleFieldError> {
        let time_code_preamble_field_length = match time_code_preamble_field_extension {
            TimeCodePreambleFieldExtension::NotExtended => TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM,
            TimeCodePreambleFieldExtension::Extended => TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM,
        };

        if time_code_preamble_field_length != self.buffer.len() {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
        }

        let time_code_preamble_field_extension = u8::from(time_code_preamble_field_extension);

        self.buffer[0] &= !0b10000000;
        self.buffer[0] |= (time_code_preamble_field_extension << 7) & 0b10000000;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn set_time_code_identification(&mut self, time_code_identification: TimeCodeIdentification) -> Result<(), TimeCodePreambleFieldError> {
        match time_code_identification {
            TimeCodeIdentification::CcsdsUnsegmentedTimeCode1958January1Epoch => (),
            TimeCodeIdentification::CcsdsUnsegmentedTimeCodeAgencyDefinedEpoch => (),
            _ => return Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification),
        }

        let time_code_identification = u8::from(time_code_identification);

        self.buffer[0] &= !0b01110000;
        self.buffer[0] |= (time_code_identification << 4) & 0b01110000;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn set_number_of_octets_of_the_basic_time_unit_minus_one(&mut self, number_of_octets_of_the_basic_time_unit_minus_one: u8) -> Result<(), TimeCodePreambleFieldError> {
        if number_of_octets_of_the_basic_time_unit_minus_one > NUMBER_OF_OCTETS_OF_THE_BASIC_TIME_UNIT_MINUS_ONE_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidNumberOfOctetsOfTheBasicTimeUnitMinusOne);
        }

        self.buffer[0] &= !0b00001100;
        self.buffer[0] |= (number_of_octets_of_the_basic_time_unit_minus_one << 2) & 0b00001100;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn set_number_of_octets_of_the_fractional_time_unit(&mut self, number_of_octets_of_the_fractional_time_unit: u8) -> Result<(), TimeCodePreambleFieldError> {
        if number_of_octets_of_the_fractional_time_unit > NUMBER_OF_OCTETS_OF_THE_FRACTIONAL_TIME_UNIT_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidNumberOfOctetsOfTheFractionalTimeUnit);
        }

        self.buffer[0] &= !0b00000011;
        self.buffer[0] |= number_of_octets_of_the_fractional_time_unit & 0b00000011;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn set_second_octet_time_code_preamble_field_extension(&mut self, time_code_preamble_field_extension: TimeCodePreambleFieldExtension) -> Result<(), TimeCodePreambleFieldError> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        if time_code_preamble_field_extension != TimeCodePreambleFieldExtension::NotExtended {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
        }

        let time_code_preamble_field_extension = u8::from(time_code_preamble_field_extension);

        self.buffer[1] &= !0b10000000;
        self.buffer[1] |= (time_code_preamble_field_extension << 7) & 0b10000000;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn set_number_of_additional_octets_of_the_basic_time(&mut self, number_of_additional_octets_of_the_basic_time: u8) -> Result<(), TimeCodePreambleFieldError> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        if number_of_additional_octets_of_the_basic_time > NUMBER_OF_ADDITIONAL_OCTETS_OF_THE_BASIC_TIME_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidNumberOfAdditionalOctetsOfTheBasicTime);
        }

        self.buffer[1] &= !0b01100000;
        self.buffer[1] |= (number_of_additional_octets_of_the_basic_time << 5) & 0b01100000;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn set_number_of_additional_octets_of_the_fractional_time(&mut self, number_of_additional_octets_of_the_fractional_time: u8) -> Result<(), TimeCodePreambleFieldError> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        if number_of_additional_octets_of_the_fractional_time > NUMBER_OF_ADDITIONAL_OCTETS_OF_THE_FRACTIONAL_TIME_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidNumberOfAdditionalOctetsOfTheFractionalTime);
        }

        self.buffer[1] &= !0b00011100;
        self.buffer[1] |= (number_of_additional_octets_of_the_fractional_time << 2) & 0b00011100;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn set_reserved_for_mission_definition(&mut self, reserved_for_mission_definition: u8) -> Result<(), TimeCodePreambleFieldError> {
        if self.buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidLength);
        }

        if reserved_for_mission_definition > RESERVED_FOR_MISSION_DEFINITION_MAXIMUM {
            return Err(TimeCodePreambleFieldError::InvalidReservedForMissionDefinition);
        }

        self.buffer[1] &= !0b00000011;
        self.buffer[1] |= reserved_for_mission_definition & 0b00000011;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodeIdentification;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldExtension;
    use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;

    #[test]
    fn writes_each_field_in_place() {
        let mut buffer = [0u8; 2];

        match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(mut time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.set_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::Extended), Ok(()));
                assert_eq!(time_code_preamble_field.set_time_code_identification(TimeCodeIdentification::CcsdsUnsegmentedTimeCodeAgencyDefinedEpoch), Ok(()));
                assert_eq!(time_code_preamble_field.set_number_of_octets_of_the_basic_time_unit_minus_one(0b11), Ok(()));
                assert_eq!(time_code_preamble_field.set_number_of_octets_of_the_fractional_time_unit(0b01), Ok(()));
                assert_eq!(time_code_preamble_field.set_second_octet_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::NotExtended), Ok(()));
                assert_eq!(time_code_preamble_field.set_number_of_additional_octets_of_the_basic_time(0b11), Ok(()));
                assert_eq!(time_code_preamble_field.set_number_of_additional_octets_of_the_fractional_time(0b101), Ok(()));
                assert_eq!(time_code_preamble_field.set_reserved_for_mission_definition(0b01), Ok(()));
                assert_eq!(time_code_preamble_field.basic_time_unit_length(), 7);
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }

        assert_eq!(buffer, [0b1010_1101, 0b0111_0101]);
        assert!(TimeCodePreambleField::new(&buffer).is_ok());
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 1];

        match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(mut time_code_preamble_field) => {
                assert_eq!(time_code_preamble_field.set_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::Extended), Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
                assert_eq!(time_code_preamble_field.set_time_code_identification(TimeCodeIdentification::CcsdsDaySegmentedTimeCode), Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
                assert_eq!(time_code_preamble_field.set_number_of_octets_of_the_basic_time_unit_minus_one(0b100), Err(TimeCodePreambleFieldError::InvalidNumberOfOctetsOfTheBasicTimeUnitMinusOne));
                assert_eq!(time_code_preamble_field.set_number_of_octets_of_the_fractional_time_unit(0b100), Err(TimeCodePreambleFieldError::InvalidNumberOfOctetsOfTheFractionalTimeUnit));
                assert_eq!(time_code_preamble_field.set_number_of_additional_octets_of_the_basic_time(0), Err(TimeCodePreambleFieldError::InvalidLength));
                assert_eq!(time_code_preamble_field.set_reserved_for_mission_definition(0), Err(TimeCodePreambleFieldError::InvalidLength));
            },
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        }

        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0u8; 3]).err(), Some(TimeCodePreambleFieldError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_time_code_preamble_field_through_mutable_view() {
        assert_eq!(TimeCodePreambleFieldMut::new(&mut []).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0b0100_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodeIdentification));
        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0b1001_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0b0001_0000, 0]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0b1001_0000, 0b1000_0000]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension));
        assert_eq!(TimeCodePreambleFieldMut::new(&mut [0b1001_0000, 0, 0]).and_then(|view| view.validate()).err(), Some(TimeCodePreambleFieldError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM];

        let mut time_code_preamble_field = match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        assert_eq!(time_code_preamble_field.buffer(), &[0u8; TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM]);

        time_code_preamble_field.buffer_mut().fill(0xFF);

        assert_eq!(time_code_preamble_field.buffer(), &[0xFF; TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM]);
        assert_eq!(buffer, [0xFF; TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM]);
    }

    #[test]
    fn into_buffer_mut_outlives_time_code_preamble_field_mut() {
        let mut buffer = [0u8; TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM];

        let octets = match TimeCodePreambleFieldMut::new(&mut buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field.into_buffer_mut(),
            Err(time_code_preamble_field_error) => panic!("invalid time code preamble field: {:?}", time_code_preamble_field_error),
        };

        octets.copy_from_slice(&[0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM]);

        assert_eq!(buffer, [0xFFu8; TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM]);
    }
}
