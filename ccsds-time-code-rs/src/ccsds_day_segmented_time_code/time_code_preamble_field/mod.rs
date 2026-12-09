pub mod time_code_preamble_field;
pub mod time_code_preamble_field_mut;

use crate::time_code_field::time_code_preamble_field::TimeCodeIdentification;
use crate::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;
use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_octet;

pub const TIME_CODE_PREAMBLE_FIELD_LENGTH: usize = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCodePreambleFieldError {
    InvalidLength,
    InvalidTimeCodePreambleFieldExtension,
    InvalidTimeCodeIdentification,
    InvalidLengthOfSubmillisecondSegment,
}

pub const EPOCH_IDENTIFICATION_1958_JANUARY_1_EPOCH: u8 = 0b0;
pub const EPOCH_IDENTIFICATION_AGENCY_DEFINED_EPOCH: u8 = 0b1;

/// CCSDS 301.0-B-4 - 3.3.2 P-Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EpochIdentification {
    Epoch1958January1,
    AgencyDefinedEpoch,
}

impl TryFrom<u8> for EpochIdentification {
    type Error = u8;

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    fn try_from(epoch_identification: u8) -> Result<Self, Self::Error> {
        match epoch_identification {
            EPOCH_IDENTIFICATION_1958_JANUARY_1_EPOCH => Ok(EpochIdentification::Epoch1958January1),
            EPOCH_IDENTIFICATION_AGENCY_DEFINED_EPOCH => Ok(EpochIdentification::AgencyDefinedEpoch),
            _ => Err(epoch_identification),
        }
    }
}

impl From<EpochIdentification> for u8 {
    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    fn from(epoch_identification: EpochIdentification) -> u8 {
        match epoch_identification {
            EpochIdentification::Epoch1958January1 => EPOCH_IDENTIFICATION_1958_JANUARY_1_EPOCH,
            EpochIdentification::AgencyDefinedEpoch => EPOCH_IDENTIFICATION_AGENCY_DEFINED_EPOCH,
        }
    }
}

pub const LENGTH_OF_DAY_SEGMENT_16_BIT: u8 = 0b0;
pub const LENGTH_OF_DAY_SEGMENT_24_BIT: u8 = 0b1;

/// CCSDS 301.0-B-4 - 3.3.2 P-Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthOfDaySegment {
    SixteenBit,
    TwentyFourBit,
}

impl TryFrom<u8> for LengthOfDaySegment {
    type Error = u8;

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    fn try_from(length_of_day_segment: u8) -> Result<Self, Self::Error> {
        match length_of_day_segment {
            LENGTH_OF_DAY_SEGMENT_16_BIT => Ok(LengthOfDaySegment::SixteenBit),
            LENGTH_OF_DAY_SEGMENT_24_BIT => Ok(LengthOfDaySegment::TwentyFourBit),
            _ => Err(length_of_day_segment),
        }
    }
}

impl From<LengthOfDaySegment> for u8 {
    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    fn from(length_of_day_segment: LengthOfDaySegment) -> u8 {
        match length_of_day_segment {
            LengthOfDaySegment::SixteenBit => LENGTH_OF_DAY_SEGMENT_16_BIT,
            LengthOfDaySegment::TwentyFourBit => LENGTH_OF_DAY_SEGMENT_24_BIT,
        }
    }
}

pub const LENGTH_OF_SUBMILLISECOND_SEGMENT_ABSENT: u8 = 0b00;
pub const LENGTH_OF_SUBMILLISECOND_SEGMENT_16_BIT: u8 = 0b01;
pub const LENGTH_OF_SUBMILLISECOND_SEGMENT_32_BIT: u8 = 0b10;
pub const LENGTH_OF_SUBMILLISECOND_SEGMENT_RESERVED: u8 = 0b11;

/// CCSDS 301.0-B-4 - 3.3.2 P-Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthOfSubmillisecondSegment {
    Absent,
    SixteenBit,
    ThirtyTwoBit,
    Reserved,
}

impl TryFrom<u8> for LengthOfSubmillisecondSegment {
    type Error = u8;

    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    fn try_from(length_of_submillisecond_segment: u8) -> Result<Self, Self::Error> {
        match length_of_submillisecond_segment {
            LENGTH_OF_SUBMILLISECOND_SEGMENT_ABSENT => Ok(LengthOfSubmillisecondSegment::Absent),
            LENGTH_OF_SUBMILLISECOND_SEGMENT_16_BIT => Ok(LengthOfSubmillisecondSegment::SixteenBit),
            LENGTH_OF_SUBMILLISECOND_SEGMENT_32_BIT => Ok(LengthOfSubmillisecondSegment::ThirtyTwoBit),
            LENGTH_OF_SUBMILLISECOND_SEGMENT_RESERVED => Ok(LengthOfSubmillisecondSegment::Reserved),
            _ => Err(length_of_submillisecond_segment),
        }
    }
}

impl From<LengthOfSubmillisecondSegment> for u8 {
    /// CCSDS 301.0-B-4 - 3.3.2 P-Field
    fn from(length_of_submillisecond_segment: LengthOfSubmillisecondSegment) -> u8 {
        match length_of_submillisecond_segment {
            LengthOfSubmillisecondSegment::Absent => LENGTH_OF_SUBMILLISECOND_SEGMENT_ABSENT,
            LengthOfSubmillisecondSegment::SixteenBit => LENGTH_OF_SUBMILLISECOND_SEGMENT_16_BIT,
            LengthOfSubmillisecondSegment::ThirtyTwoBit => LENGTH_OF_SUBMILLISECOND_SEGMENT_32_BIT,
            LengthOfSubmillisecondSegment::Reserved => LENGTH_OF_SUBMILLISECOND_SEGMENT_RESERVED,
        }
    }
}

/// CCSDS 301.0-B-4 - 3.3.2 P-Field
pub(crate) fn validate_time_code_preamble_field(buffer: &[u8]) -> Result<(), TimeCodePreambleFieldError> {
    if buffer.len() != TIME_CODE_PREAMBLE_FIELD_LENGTH {
        return Err(TimeCodePreambleFieldError::InvalidLength);
    }

    let octet = time_code_preamble_field_octet(buffer, 0);

    if octet.time_code_preamble_field_extension() != TimeCodePreambleFieldExtension::NotExtended {
        return Err(TimeCodePreambleFieldError::InvalidTimeCodePreambleFieldExtension);
    }

    if octet.time_code_identification() != TimeCodeIdentification::CcsdsDaySegmentedTimeCode {
        return Err(TimeCodePreambleFieldError::InvalidTimeCodeIdentification);
    }

    if buffer[0] & 0b00000011 == LENGTH_OF_SUBMILLISECOND_SEGMENT_RESERVED {
        return Err(TimeCodePreambleFieldError::InvalidLengthOfSubmillisecondSegment);
    }

    Ok(())
}
