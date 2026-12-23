pub use crate::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCodeError;
pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

use core::unreachable;

use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::CalendarVariationFlag;
use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

/// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
pub struct CcsdsCalendarSegmentedTimeCode<'a> {
    buffer: &'a [u8],
    calendar_variation_flag: CalendarVariationFlag,
    resolution: u8,
}

impl<'a> CcsdsCalendarSegmentedTimeCode<'a> {
    /// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
    pub fn new(buffer: &'a [u8]) -> Result<Self, CcsdsCalendarSegmentedTimeCodeError> {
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
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
    pub fn validate(&self) -> Result<(), CcsdsCalendarSegmentedTimeCodeError> {
        let time_code_preamble_field = self.time_code_preamble_field();

        if let Err(time_code_preamble_field_error) = time_code_preamble_field.validate() {
            return Err(CcsdsCalendarSegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error));
        }

        if let Err(time_specification_field_error) = self.time_specification_field().validate() {
            return Err(CcsdsCalendarSegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error));
        }

        Ok(())
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn time_code_preamble_field(&self) -> TimeCodePreambleField<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn time_specification_field(&self) -> TimeSpecificationField<'a> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end], self.calendar_variation_flag, self.resolution) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.2 P-Field
    pub fn into_time_code_preamble_field(self) -> TimeCodePreambleField<'a> {
        let time_code_preamble_field_start = 0usize;
        let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

        match TimeCodePreambleField::new(&self.buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 301.0-B-4 - 3.4.1 T-Field
    pub fn into_time_specification_field(self) -> TimeSpecificationField<'a> {
        let time_specification_field_start = TIME_CODE_PREAMBLE_FIELD_LENGTH;
        let time_specification_field_end = self.buffer.len();

        match TimeSpecificationField::new(&self.buffer[time_specification_field_start..time_specification_field_end], self.calendar_variation_flag, self.resolution) {
            Ok(time_specification_field) => time_specification_field,
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCodeError;
    use crate::ccsds_calendar_segmented_time_code::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCode;
    use crate::ccsds_calendar_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

    #[test]
    fn reads_time_code() {
        let buffer = [0b0101_0001, 0x19, 0x88, 0x01, 0x18, 0x17, 0x20, 0x43, 0x12];

        match CcsdsCalendarSegmentedTimeCode::new(&buffer) {
            Ok(ccsds_calendar_segmented_time_code) => {
                assert_eq!(ccsds_calendar_segmented_time_code.time_specification_field().year(), Ok(1988));
                assert_eq!(ccsds_calendar_segmented_time_code.time_specification_field().subsecond(0), Ok(12));
            },
            Err(ccsds_calendar_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_calendar_segmented_time_code_error),
        }
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(CcsdsCalendarSegmentedTimeCode::new(&[]).and_then(|view| view.validate()).err(), Some(CcsdsCalendarSegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsCalendarSegmentedTimeCode::new(&[0b0101_0111, 0, 0, 0, 0, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsCalendarSegmentedTimeCodeError::TimeSpecificationFieldError(TimeSpecificationFieldError::InvalidResolution)));
        assert_eq!(CcsdsCalendarSegmentedTimeCode::new(&[0b0101_0000, 0x19, 0x88, 0x13, 0x01, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsCalendarSegmentedTimeCodeError::TimeSpecificationFieldError(TimeSpecificationFieldError::InvalidMonthOfYear)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0b0101_1000, 0x20, 0x24, 0x00, 0x01, 0x00, 0x00, 0x00];

        let (octets, time_code_preamble_field, time_specification_field) = match CcsdsCalendarSegmentedTimeCode::new(&buffer) {
            Ok(ccsds_calendar_segmented_time_code) => (ccsds_calendar_segmented_time_code.buffer(), ccsds_calendar_segmented_time_code.time_code_preamble_field(), ccsds_calendar_segmented_time_code.time_specification_field()),
            Err(ccsds_calendar_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_calendar_segmented_time_code_error),
        };

        assert_eq!(octets, &buffer);
        assert_eq!(time_code_preamble_field.buffer(), &[0b0101_1000]);
        assert_eq!(time_specification_field.buffer(), &[0x20, 0x24, 0x00, 0x01, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn into_subfields_outlive_ccsds_calendar_segmented_time_code() {
        let buffer = [0b0101_1000, 0x20, 0x24, 0x00, 0x01, 0x00, 0x00, 0x00];

        let time_code_preamble_field = match CcsdsCalendarSegmentedTimeCode::new(&buffer) {
            Ok(ccsds_calendar_segmented_time_code) => ccsds_calendar_segmented_time_code.into_time_code_preamble_field(),
            Err(ccsds_calendar_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_calendar_segmented_time_code_error),
        };

        let time_specification_field = match CcsdsCalendarSegmentedTimeCode::new(&buffer) {
            Ok(ccsds_calendar_segmented_time_code) => ccsds_calendar_segmented_time_code.into_time_specification_field(),
            Err(ccsds_calendar_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_calendar_segmented_time_code_error),
        };

        assert_eq!(time_code_preamble_field.buffer(), &[0b0101_1000]);
        assert_eq!(time_specification_field.buffer(), &[0x20, 0x24, 0x00, 0x01, 0x00, 0x00, 0x00]);
    }
}
