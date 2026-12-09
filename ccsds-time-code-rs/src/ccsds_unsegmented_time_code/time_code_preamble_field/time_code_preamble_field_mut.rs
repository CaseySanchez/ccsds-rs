use crate::ccsds_unsegmented_time_code::time_code_preamble_field::NUMBER_OF_ADDITIONAL_OCTETS_OF_THE_BASIC_TIME_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::NUMBER_OF_ADDITIONAL_OCTETS_OF_THE_FRACTIONAL_TIME_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::NUMBER_OF_OCTETS_OF_THE_BASIC_TIME_UNIT_MINUS_ONE_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::NUMBER_OF_OCTETS_OF_THE_FRACTIONAL_TIME_UNIT_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::RESERVED_FOR_MISSION_DEFINITION_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field_length;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::validate_time_code_identification;

pub use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
pub use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
pub use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

/// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
pub struct TimeCodePreambleFieldMut<'a> {
    pub buffer: &'a mut [u8],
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
    pub fn time_code_preamble_field(&self) -> TimeCodePreambleField<'_> {
        TimeCodePreambleField { buffer: self.buffer }
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn set_time_code_preamble_field_extension(&mut self, time_code_preamble_field_extension: TimeCodePreambleFieldExtension) -> Result<(), TimeCodePreambleFieldError> {
        if time_code_preamble_field_length(time_code_preamble_field_extension) != self.buffer.len() {
            return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
        }

        let time_code_preamble_field_extension = u8::from(time_code_preamble_field_extension);

        self.buffer[0] &= !0b10000000;
        self.buffer[0] |= (time_code_preamble_field_extension << 7) & 0b10000000;

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.2.2 P-Field Description
    pub fn set_time_code_identification(&mut self, time_code_identification: TimeCodeIdentification) -> Result<(), TimeCodePreambleFieldError> {
        if let Err(time_code_preamble_field_error) = validate_time_code_identification(time_code_identification) {
            return Err(time_code_preamble_field_error);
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
}

#[cfg(test)]
mod test {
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
                assert_eq!(time_code_preamble_field.time_code_preamble_field().basic_time_unit_length(), 7);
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
}
