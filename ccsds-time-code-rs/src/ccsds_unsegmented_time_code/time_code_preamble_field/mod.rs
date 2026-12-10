pub mod time_code_preamble_field;
pub mod time_code_preamble_field_mut;

pub const TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM: usize = 1;
pub const TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM: usize = 2;

pub const NUMBER_OF_OCTETS_OF_THE_BASIC_TIME_UNIT_MINUS_ONE_MAXIMUM: u8 = 0b11;
pub const NUMBER_OF_OCTETS_OF_THE_FRACTIONAL_TIME_UNIT_MAXIMUM: u8 = 0b11;
pub const NUMBER_OF_ADDITIONAL_OCTETS_OF_THE_BASIC_TIME_MAXIMUM: u8 = 0b11;
pub const NUMBER_OF_ADDITIONAL_OCTETS_OF_THE_FRACTIONAL_TIME_MAXIMUM: u8 = 0b111;
pub const RESERVED_FOR_MISSION_DEFINITION_MAXIMUM: u8 = 0b11;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCodePreambleFieldError {
    InvalidLength,
    InvalidTimeCodePreambleFieldExtension,
    InvalidTimeCodeIdentification,
    InvalidNumberOfOctetsOfTheBasicTimeUnitMinusOne,
    InvalidNumberOfOctetsOfTheFractionalTimeUnit,
    InvalidNumberOfAdditionalOctetsOfTheBasicTime,
    InvalidNumberOfAdditionalOctetsOfTheFractionalTime,
    InvalidReservedForMissionDefinition,
}

