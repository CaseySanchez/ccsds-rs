pub use crate::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCodeError;
pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;
pub use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;

/// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
pub struct CcsdsCalendarSegmentedTimeCodeMut<'a> {
    pub time_code_preamble_field: TimeCodePreambleFieldMut<'a>,
    pub time_specification_field: TimeSpecificationFieldMut<'a>,
}

impl<'a> CcsdsCalendarSegmentedTimeCodeMut<'a> {
    /// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, CcsdsCalendarSegmentedTimeCodeError> {
        let (time_code_preamble_field_buffer, time_specification_field_buffer) = match buffer.split_at_mut_checked(TIME_CODE_PREAMBLE_FIELD_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(CcsdsCalendarSegmentedTimeCodeError::InvalidLength),
        };

        let time_code_preamble_field = match TimeCodePreambleFieldMut::new(time_code_preamble_field_buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(time_code_preamble_field_error) => return Err(CcsdsCalendarSegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error)),
        };

        let time_specification_field = match TimeSpecificationFieldMut::new(time_specification_field_buffer, time_code_preamble_field.calendar_variation_flag(), time_code_preamble_field.resolution()) {
            Ok(time_specification_field) => time_specification_field,
            Err(time_specification_field_error) => return Err(CcsdsCalendarSegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error)),
        };

        Ok(Self {
            time_code_preamble_field,
            time_specification_field,
        })
    }

    /// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
    pub fn validate(&self) -> Result<(), CcsdsCalendarSegmentedTimeCodeError> {
        if let Err(time_code_preamble_field_error) = self.time_code_preamble_field.validate() {
            return Err(CcsdsCalendarSegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error));
        }

        if let Err(time_specification_field_error) = self.time_specification_field.validate() {
            return Err(CcsdsCalendarSegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error));
        }

        Ok(())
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
            Ok(mut ccsds_calendar_segmented_time_code) => assert_eq!(ccsds_calendar_segmented_time_code.time_specification_field.set_day_of_year(60), Ok(())),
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
}
