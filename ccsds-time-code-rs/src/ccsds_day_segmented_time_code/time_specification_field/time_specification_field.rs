use crate::ccsds_day_segmented_time_code::time_specification_field::DAY_SEGMENT_16_BIT_LENGTH;
use crate::ccsds_day_segmented_time_code::time_specification_field::DAY_SEGMENT_24_BIT_LENGTH;
use crate::ccsds_day_segmented_time_code::time_specification_field::MILLISECOND_OF_DAY_SEGMENT_LENGTH;
use crate::ccsds_day_segmented_time_code::time_specification_field::SUBMILLISECOND_SEGMENT_16_BIT_LENGTH;
use crate::ccsds_day_segmented_time_code::time_specification_field::SUBMILLISECOND_SEGMENT_32_BIT_LENGTH;
use crate::range_of_segment_counters::MICROSECOND_OF_MILLISECOND_MAXIMUM;
use crate::range_of_segment_counters::MILLISECOND_OF_DAY_MAXIMUM;

pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfDaySegment;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::LengthOfSubmillisecondSegment;
pub use crate::ccsds_day_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.3.1 T-Field
pub struct TimeSpecificationField<'a> {
    buffer: &'a [u8],
    length_of_day_segment: LengthOfDaySegment,
    length_of_submillisecond_segment: LengthOfSubmillisecondSegment,
}

impl<'a> TimeSpecificationField<'a> {
    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn new(buffer: &'a [u8], length_of_day_segment: LengthOfDaySegment, length_of_submillisecond_segment: LengthOfSubmillisecondSegment) -> Result<Self, TimeSpecificationFieldError> {
        let day_segment_length = match length_of_day_segment {
            LengthOfDaySegment::SixteenBit => DAY_SEGMENT_16_BIT_LENGTH,
            LengthOfDaySegment::TwentyFourBit => DAY_SEGMENT_24_BIT_LENGTH,
        };

        let submillisecond_segment_length = match length_of_submillisecond_segment {
            LengthOfSubmillisecondSegment::Absent => 0,
            LengthOfSubmillisecondSegment::SixteenBit => SUBMILLISECOND_SEGMENT_16_BIT_LENGTH,
            LengthOfSubmillisecondSegment::ThirtyTwoBit => SUBMILLISECOND_SEGMENT_32_BIT_LENGTH,
            LengthOfSubmillisecondSegment::Reserved => return Err(TimeSpecificationFieldError::InvalidLengthOfSubmillisecondSegment),
        };

        if buffer.len() != day_segment_length + MILLISECOND_OF_DAY_SEGMENT_LENGTH + submillisecond_segment_length {
            return Err(TimeSpecificationFieldError::InvalidLength);
        }

        Ok(Self {
            buffer,
            length_of_day_segment,
            length_of_submillisecond_segment,
        })
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
    pub fn validate(&self) -> Result<(), TimeSpecificationFieldError> {
        if self.millisecond_of_day() > MILLISECOND_OF_DAY_MAXIMUM {
            return Err(TimeSpecificationFieldError::InvalidMillisecondOfDay);
        }

        if self.length_of_submillisecond_segment == LengthOfSubmillisecondSegment::SixteenBit
            && let Some(submillisecond_of_millisecond) = self.submillisecond_of_millisecond()
            && submillisecond_of_millisecond > MICROSECOND_OF_MILLISECOND_MAXIMUM
        {
            return Err(TimeSpecificationFieldError::InvalidSubmillisecondOfMillisecond);
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    fn day_segment_length(&self) -> usize {
        match self.length_of_day_segment {
            LengthOfDaySegment::SixteenBit => DAY_SEGMENT_16_BIT_LENGTH,
            LengthOfDaySegment::TwentyFourBit => DAY_SEGMENT_24_BIT_LENGTH,
        }
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn day(&self) -> u32 {
        let day_start = 0usize;
        let day_end = day_start + self.day_segment_length();

        let mut day = 0u32;

        for octet in &self.buffer[day_start..day_end] {
            day <<= 8;
            day |= *octet as u32;
        }

        day
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn millisecond_of_day(&self) -> u32 {
        let day_start = 0usize;
        let day_end = day_start + self.day_segment_length();
        let millisecond_of_day_start = day_end;
        let millisecond_of_day_end = millisecond_of_day_start + MILLISECOND_OF_DAY_SEGMENT_LENGTH;

        let mut millisecond_of_day = 0u32;

        for octet in &self.buffer[millisecond_of_day_start..millisecond_of_day_end] {
            millisecond_of_day <<= 8;
            millisecond_of_day |= *octet as u32;
        }

        millisecond_of_day
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn submillisecond_of_millisecond(&self) -> Option<u32> {
        let day_start = 0usize;
        let day_end = day_start + self.day_segment_length();
        let millisecond_of_day_start = day_end;
        let millisecond_of_day_end = millisecond_of_day_start + MILLISECOND_OF_DAY_SEGMENT_LENGTH;
        let submillisecond_of_millisecond_start = millisecond_of_day_end;
        let submillisecond_of_millisecond_end = self.buffer.len();

        if submillisecond_of_millisecond_end == submillisecond_of_millisecond_start {
            return None;
        }

        let mut submillisecond_of_millisecond = 0u32;

        for octet in &self.buffer[submillisecond_of_millisecond_start..submillisecond_of_millisecond_end] {
            submillisecond_of_millisecond <<= 8;
            submillisecond_of_millisecond |= *octet as u32;
        }

        Some(submillisecond_of_millisecond)
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_day_segmented_time_code::time_specification_field::TimeSpecificationFieldError;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field::LengthOfDaySegment;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field::LengthOfSubmillisecondSegment;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

    #[test]
    fn reads_each_segment() {
        let buffer = [0x00, 0x01, 0x05, 0x26, 0x5F, 0xE7, 0x03, 0xE7];

        match TimeSpecificationField::new(&buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::SixteenBit) {
            Ok(time_specification_field) => {
                assert_eq!(time_specification_field.day(), 1);
                assert_eq!(time_specification_field.millisecond_of_day(), 86_400_999);
                assert_eq!(time_specification_field.submillisecond_of_millisecond(), Some(999));
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }
    }

    #[test]
    fn reads_24_bit_day_without_submillisecond_segment() {
        let buffer = [0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00];

        match TimeSpecificationField::new(&buffer, LengthOfDaySegment::TwentyFourBit, LengthOfSubmillisecondSegment::Absent) {
            Ok(time_specification_field) => {
                assert_eq!(time_specification_field.day(), 0xFF_FFFF);
                assert_eq!(time_specification_field.submillisecond_of_millisecond(), None);
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }
    }

    #[test]
    fn accepts_any_32_bit_submillisecond_segment() {
        let buffer = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF];

        assert!(TimeSpecificationField::new(&buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::ThirtyTwoBit).is_ok());
    }

    #[test]
    fn rejects_invalid_time_specification_field() {
        assert_eq!(TimeSpecificationField::new(&[0; 6], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Reserved).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidLengthOfSubmillisecondSegment));
        assert_eq!(TimeSpecificationField::new(&[0; 7], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidLength));
        assert_eq!(TimeSpecificationField::new(&[0x00, 0x00, 0x05, 0x26, 0x5F, 0xE8], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidMillisecondOfDay));
        assert_eq!(TimeSpecificationField::new(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0xE8], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::SixteenBit).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidSubmillisecondOfMillisecond));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 6];

        let octets = match TimeSpecificationField::new(&buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent) {
            Ok(time_specification_field) => time_specification_field.buffer(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_time_specification_field() {
        let buffer = [0xFFu8; 6];

        let octets = match TimeSpecificationField::new(&buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent) {
            Ok(time_specification_field) => time_specification_field.into_buffer(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(octets, &buffer);
    }
}
