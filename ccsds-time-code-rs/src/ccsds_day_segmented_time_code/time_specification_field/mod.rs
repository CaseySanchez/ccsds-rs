pub mod time_specification_field;
pub mod time_specification_field_mut;

use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfDaySegment;
use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfSubmillisecondSegment;
use crate::range_of_segment_counters::MICROSECOND_OF_MILLISECOND_MAXIMUM;
use crate::range_of_segment_counters::MILLISECOND_OF_DAY_MAXIMUM;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub const DAY_SEGMENT_16_BIT_LENGTH: usize = 2;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub const DAY_SEGMENT_24_BIT_LENGTH: usize = 3;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub const MILLISECOND_OF_DAY_SEGMENT_LENGTH: usize = 4;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub const SUBMILLISECOND_SEGMENT_16_BIT_LENGTH: usize = 2;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub const SUBMILLISECOND_SEGMENT_32_BIT_LENGTH: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeSpecificationFieldError {
    InvalidLength,
    InvalidLengthOfSubmillisecondSegment,
    InvalidDay,
    InvalidMillisecondOfDay,
    InvalidSubmillisecondOfMillisecond,
}

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub fn day_segment_length(length_of_day_segment: LengthOfDaySegment) -> usize {
    match length_of_day_segment {
        LengthOfDaySegment::SixteenBit => DAY_SEGMENT_16_BIT_LENGTH,
        LengthOfDaySegment::TwentyFourBit => DAY_SEGMENT_24_BIT_LENGTH,
    }
}

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub fn submillisecond_segment_length(length_of_submillisecond_segment: LengthOfSubmillisecondSegment) -> Result<usize, TimeSpecificationFieldError> {
    match length_of_submillisecond_segment {
        LengthOfSubmillisecondSegment::Absent => Ok(0),
        LengthOfSubmillisecondSegment::SixteenBit => Ok(SUBMILLISECOND_SEGMENT_16_BIT_LENGTH),
        LengthOfSubmillisecondSegment::ThirtyTwoBit => Ok(SUBMILLISECOND_SEGMENT_32_BIT_LENGTH),
        LengthOfSubmillisecondSegment::Reserved => Err(TimeSpecificationFieldError::InvalidLengthOfSubmillisecondSegment),
    }
}

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub fn time_specification_field_length(length_of_day_segment: LengthOfDaySegment, length_of_submillisecond_segment: LengthOfSubmillisecondSegment) -> Result<usize, TimeSpecificationFieldError> {
    match submillisecond_segment_length(length_of_submillisecond_segment) {
        Ok(submillisecond_segment_length) => Ok(day_segment_length(length_of_day_segment) + MILLISECOND_OF_DAY_SEGMENT_LENGTH + submillisecond_segment_length),
        Err(time_specification_field_error) => Err(time_specification_field_error),
    }
}

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn validate_millisecond_of_day(millisecond_of_day: u32) -> Result<(), TimeSpecificationFieldError> {
    if millisecond_of_day > MILLISECOND_OF_DAY_MAXIMUM {
        return Err(TimeSpecificationFieldError::InvalidMillisecondOfDay);
    }

    Ok(())
}

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn validate_submillisecond_of_millisecond(length_of_submillisecond_segment: LengthOfSubmillisecondSegment, submillisecond_of_millisecond: u32) -> Result<(), TimeSpecificationFieldError> {
    match length_of_submillisecond_segment {
        LengthOfSubmillisecondSegment::SixteenBit => {
            if submillisecond_of_millisecond > MICROSECOND_OF_MILLISECOND_MAXIMUM {
                return Err(TimeSpecificationFieldError::InvalidSubmillisecondOfMillisecond);
            }

            Ok(())
        },
        LengthOfSubmillisecondSegment::ThirtyTwoBit => Ok(()),
        _ => Err(TimeSpecificationFieldError::InvalidLengthOfSubmillisecondSegment),
    }
}

pub(crate) fn read_segment(buffer: &[u8]) -> u32 {
    let mut segment = 0u32;

    for octet in buffer {
        segment = (segment << 8) | *octet as u32;
    }

    segment
}

pub(crate) fn write_segment(buffer: &mut [u8], segment: u32) {
    let mut remaining_segment = segment;

    for octet in buffer.iter_mut().rev() {
        *octet = remaining_segment as u8;
        remaining_segment >>= 8;
    }
}
