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
pub struct TimeSpecificationFieldMut<'a> {
    buffer: &'a mut [u8],
    length_of_day_segment: LengthOfDaySegment,
    length_of_submillisecond_segment: LengthOfSubmillisecondSegment,
}

impl<'a> TimeSpecificationFieldMut<'a> {
    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn new(buffer: &'a mut [u8], length_of_day_segment: LengthOfDaySegment, length_of_submillisecond_segment: LengthOfSubmillisecondSegment) -> Result<Self, TimeSpecificationFieldError> {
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
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_day(&mut self, day: u32) -> Result<(), TimeSpecificationFieldError> {
        let day_start = 0usize;
        let day_end = day_start + self.day_segment_length();

        if day.checked_shr(8 * (day_end - day_start) as u32).unwrap_or(0) != 0 {
            return Err(TimeSpecificationFieldError::InvalidDay);
        }

        let mut remaining_day = day;

        for octet in self.buffer[day_start..day_end].iter_mut().rev() {
            *octet = remaining_day as u8;
            remaining_day >>= 8;
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn set_millisecond_of_day(&mut self, millisecond_of_day: u32) -> Result<(), TimeSpecificationFieldError> {
        if millisecond_of_day > MILLISECOND_OF_DAY_MAXIMUM {
            return Err(TimeSpecificationFieldError::InvalidMillisecondOfDay);
        }

        let day_start = 0usize;
        let day_end = day_start + self.day_segment_length();
        let millisecond_of_day_start = day_end;
        let millisecond_of_day_end = millisecond_of_day_start + MILLISECOND_OF_DAY_SEGMENT_LENGTH;

        let mut remaining_millisecond_of_day = millisecond_of_day;

        for octet in self.buffer[millisecond_of_day_start..millisecond_of_day_end].iter_mut().rev() {
            *octet = remaining_millisecond_of_day as u8;
            remaining_millisecond_of_day >>= 8;
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn set_submillisecond_of_millisecond(&mut self, submillisecond_of_millisecond: u32) -> Result<(), TimeSpecificationFieldError> {
        match self.length_of_submillisecond_segment {
            LengthOfSubmillisecondSegment::SixteenBit => {
                if submillisecond_of_millisecond > MICROSECOND_OF_MILLISECOND_MAXIMUM {
                    return Err(TimeSpecificationFieldError::InvalidSubmillisecondOfMillisecond);
                }
            },
            LengthOfSubmillisecondSegment::ThirtyTwoBit => (),
            _ => return Err(TimeSpecificationFieldError::InvalidLengthOfSubmillisecondSegment),
        }

        let day_start = 0usize;
        let day_end = day_start + self.day_segment_length();
        let millisecond_of_day_start = day_end;
        let millisecond_of_day_end = millisecond_of_day_start + MILLISECOND_OF_DAY_SEGMENT_LENGTH;
        let submillisecond_of_millisecond_start = millisecond_of_day_end;
        let submillisecond_of_millisecond_end = self.buffer.len();

        let mut remaining_submillisecond_of_millisecond = submillisecond_of_millisecond;

        for octet in self.buffer[submillisecond_of_millisecond_start..submillisecond_of_millisecond_end].iter_mut().rev() {
            *octet = remaining_submillisecond_of_millisecond as u8;
            remaining_submillisecond_of_millisecond >>= 8;
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.3.1 T-Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_day_segmented_time_code::time_specification_field::TimeSpecificationFieldError;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field_mut::LengthOfDaySegment;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field_mut::LengthOfSubmillisecondSegment;
    use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

    #[test]
    fn writes_each_segment_in_place() {
        let mut buffer = [0u8; 8];

        match TimeSpecificationFieldMut::new(&mut buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::SixteenBit) {
            Ok(mut time_specification_field) => {
                assert_eq!(time_specification_field.set_day(0x1234), Ok(()));
                assert_eq!(time_specification_field.set_millisecond_of_day(86_400_999), Ok(()));
                assert_eq!(time_specification_field.set_submillisecond_of_millisecond(999), Ok(()));
                assert_eq!(time_specification_field.day(), 0x1234);
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }

        assert_eq!(buffer, [0x12, 0x34, 0x05, 0x26, 0x5F, 0xE7, 0x03, 0xE7]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 6];

        match TimeSpecificationFieldMut::new(&mut buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent) {
            Ok(mut time_specification_field) => {
                assert_eq!(time_specification_field.set_day(0x1_0000), Err(TimeSpecificationFieldError::InvalidDay));
                assert_eq!(time_specification_field.set_millisecond_of_day(86_401_000), Err(TimeSpecificationFieldError::InvalidMillisecondOfDay));
                assert_eq!(time_specification_field.set_submillisecond_of_millisecond(0), Err(TimeSpecificationFieldError::InvalidLengthOfSubmillisecondSegment));
            },
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        }
    }

    #[test]
    fn rejects_invalid_time_specification_field_through_mutable_view() {
        assert_eq!(TimeSpecificationFieldMut::new(&mut [0; 6], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Reserved).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidLengthOfSubmillisecondSegment));
        assert_eq!(TimeSpecificationFieldMut::new(&mut [0; 7], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidLength));
        assert_eq!(TimeSpecificationFieldMut::new(&mut [0x00, 0x00, 0x05, 0x26, 0x5F, 0xE8], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidMillisecondOfDay));
        assert_eq!(TimeSpecificationFieldMut::new(&mut [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0xE8], LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::SixteenBit).and_then(|view| view.validate()).err(), Some(TimeSpecificationFieldError::InvalidSubmillisecondOfMillisecond));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 6];

        let mut time_specification_field = match TimeSpecificationFieldMut::new(&mut buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent) {
            Ok(time_specification_field) => time_specification_field,
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        assert_eq!(time_specification_field.buffer(), &[0u8; 6]);

        time_specification_field.buffer_mut().fill(0xFF);

        assert_eq!(time_specification_field.buffer(), &[0xFF; 6]);
        assert_eq!(buffer, [0xFF; 6]);
    }

    #[test]
    fn into_buffer_mut_outlives_time_specification_field_mut() {
        let mut buffer = [0u8; 6];

        let octets = match TimeSpecificationFieldMut::new(&mut buffer, LengthOfDaySegment::SixteenBit, LengthOfSubmillisecondSegment::Absent) {
            Ok(time_specification_field) => time_specification_field.into_buffer_mut(),
            Err(time_specification_field_error) => panic!("invalid time specification field: {:?}", time_specification_field_error),
        };

        octets.copy_from_slice(&[0xFFu8; 6]);

        assert_eq!(buffer, [0xFFu8; 6]);
    }
}
