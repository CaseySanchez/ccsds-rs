pub use crate::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCodeError;
pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;
pub use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;
pub use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

use core::unreachable;

use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::CalendarVariationFlag;
use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
pub struct CcsdsCalendarSegmentedTimeCodeMut<'a> {
    buffer: &'a mut [u8],
    calendar_variation_flag: CalendarVariationFlag,
    resolution: u8,
}

impl<'a> CcsdsCalendarSegmentedTimeCodeMut<'a> {
    /// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, CcsdsCalendarSegmentedTimeCodeError> {
        let (time_code_preamble_field_buffer, time_specification_field_buffer) = match buffer.split_at_checked(TIME_CODE_PREAMBLE_FIELD_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(CcsdsCalendarSegmentedTimeCodeError::InvalidLength),
        };

        let time_code_preamble_field = match TimeCodePreambleField::new(time_code_preamble_field_buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        };

        let calendar_variation_flag = time_code_preamble_field.calendar_variation_flag();
        let resolution = time_code_preamble_field.resolution();

        if let Err(time_specification_field_error) = TimeSpecificationField::new(time_specification_field_buffer, calendar_variation_flag, resolution) {
            return Err(match time_specification_field_error {
                TimeSpecificationFieldError::InvalidLength => CcsdsCalendarSegmentedTimeCodeError::InvalidLength,
                _ => CcsdsCalendarSegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error),
            });
        }

        Ok(Self {
            buffer,
            calendar_variation_flag,
            resolution,
        })
    }

    /// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
    pub fn validate(&self) -> Result<(), CcsdsCalendarSegmentedTimeCodeError> {
        let time_code_preamble_field = self.time_code_preamble_field();

        if let Err(time_code_preamble_field_error) = time_code_preamble_field.validate() {
            return Err(CcsdsCalendarSegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error));
        }

        if time_code_preamble_field.calendar_variation_flag() != self.calendar_variation_flag || time_code_preamble_field.resolution() != self.resolution {
            return Err(CcsdsCalendarSegmentedTimeCodeError::InvalidLength);
        }

        if let Err(time_specification_field_error) = self.time_specification_field().validate() {
            return Err(CcsdsCalendarSegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error));
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn time_code_preamble_field(&self) -> TimeCodePreambleField<'_> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn time_code_preamble_field_mut(&mut self) -> TimeCodePreambleFieldMut<'_> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleFieldMut::new(&mut self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn time_specification_field(&self) -> TimeSpecificationField<'_> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end], self.calendar_variation_flag, self.resolution) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn time_specification_field_mut(&mut self) -> TimeSpecificationFieldMut<'_> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationFieldMut::new(&mut self.buffer[time_specification_field_start..time_specification_field_end], self.calendar_variation_flag, self.resolution) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn into_time_code_preamble_field_mut(self) -> TimeCodePreambleFieldMut<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        let buffer = self.buffer;

        match TimeCodePreambleFieldMut::new(&mut buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn into_time_specification_field_mut(self) -> TimeSpecificationFieldMut<'a> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let buffer = self.buffer;

        let time_specification_field_end = buffer.len();

        match TimeSpecificationFieldMut::new(&mut buffer[time_specification_field_start..time_specification_field_end], self.calendar_variation_flag, self.resolution) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCodeError;
    use crate::ccsds_calendar_segmented_time_code::ccsds_calendar_segmented_time_code_mut::CcsdsCalendarSegmentedTimeCodeMut;
    use crate::ccsds_calendar_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

    #[test]
    fn writes_time_specification_field_in_place() {
        let mut buffer = [0b0101_1000, 0x20, 0x24, 0x00, 0x01, 0x00, 0x00, 0x00];

        match CcsdsCalendarSegmentedTimeCodeMut::new(&mut buffer) {
            Ok(mut ccsds_calendar_segmented_time_code) => assert_eq!(ccsds_calendar_segmented_time_code.time_specification_field_mut().set_day_of_year(60), Ok(())),
            Err(ccsds_calendar_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_calendar_segmented_time_code_error),
        }

        assert_eq!(buffer, [0b0101_1000, 0x20, 0x24, 0x00, 0x60, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(CcsdsCalendarSegmentedTimeCodeMut::new(&mut []).err(), Some(CcsdsCalendarSegmentedTimeCodeError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_time_code_through_mutable_view() {
        assert_eq!(CcsdsCalendarSegmentedTimeCodeMut::new(&mut []).and_then(|view| view.validate()).err(), Some(CcsdsCalendarSegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsCalendarSegmentedTimeCodeMut::new(&mut [0b0101_0111, 0, 0, 0, 0, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsCalendarSegmentedTimeCodeError::TimeSpecificationFieldError(TimeSpecificationFieldError::InvalidResolution)));
        assert_eq!(CcsdsCalendarSegmentedTimeCodeMut::new(&mut [0b0101_0000, 0x19, 0x88, 0x13, 0x01, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsCalendarSegmentedTimeCodeError::TimeSpecificationFieldError(TimeSpecificationFieldError::InvalidMonthOfYear)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0b0101_1000, 0x20, 0x24, 0x00, 0x01, 0x00, 0x00, 0x00];

        let mut ccsds_calendar_segmented_time_code = match CcsdsCalendarSegmentedTimeCodeMut::new(&mut buffer) {
            Ok(ccsds_calendar_segmented_time_code) => ccsds_calendar_segmented_time_code,
            Err(ccsds_calendar_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_calendar_segmented_time_code_error),
        };

        assert_eq!(ccsds_calendar_segmented_time_code.buffer(), &[0b0101_1000, 0x20, 0x24, 0x00, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(ccsds_calendar_segmented_time_code.time_code_preamble_field_mut().buffer_mut(), &[0b0101_1000]);
        assert_eq!(ccsds_calendar_segmented_time_code.time_specification_field().buffer(), &[0x20, 0x24, 0x00, 0x01, 0x00, 0x00, 0x00]);

        ccsds_calendar_segmented_time_code.buffer_mut()[0] = 0b0000_0000;

        assert!(ccsds_calendar_segmented_time_code.validate().is_err());
        assert_eq!(ccsds_calendar_segmented_time_code.time_code_preamble_field().buffer(), &[0b0000_0000]);
        assert_eq!(ccsds_calendar_segmented_time_code.time_specification_field().buffer(), &[0x20, 0x24, 0x00, 0x01, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn into_subfields_outlive_ccsds_calendar_segmented_time_code_mut() {
        let mut buffer = [0b0101_1000, 0x20, 0x24, 0x00, 0x01, 0x00, 0x00, 0x00];

        let mut time_specification_field = match CcsdsCalendarSegmentedTimeCodeMut::new(&mut buffer) {
            Ok(ccsds_calendar_segmented_time_code) => ccsds_calendar_segmented_time_code.into_time_specification_field_mut(),
            Err(ccsds_calendar_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_calendar_segmented_time_code_error),
        };

        time_specification_field.buffer_mut().copy_from_slice(&[0x19, 0x88, 0x01, 0x18, 0x17, 0x20, 0x43]);

        assert_eq!(buffer, [0b0101_1000, 0x19, 0x88, 0x01, 0x18, 0x17, 0x20, 0x43]);

        let mut time_code_preamble_field = match CcsdsCalendarSegmentedTimeCodeMut::new(&mut buffer) {
            Ok(ccsds_calendar_segmented_time_code) => ccsds_calendar_segmented_time_code.into_time_code_preamble_field_mut(),
            Err(ccsds_calendar_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_calendar_segmented_time_code_error),
        };

        time_code_preamble_field.buffer_mut().copy_from_slice(&[0b0000_0000]);

        assert_eq!(buffer, [0b0000_0000, 0x19, 0x88, 0x01, 0x18, 0x17, 0x20, 0x43]);
    }
}
