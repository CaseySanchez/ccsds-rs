pub use crate::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCodeError;
pub use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::ccsds_calendar_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;

/// CCSDS 301.0-B-4 - 3.4 CCSDS Calendar Segmented Time Code (CCS)
pub struct CcsdsCalendarSegmentedTimeCode<'a> {
    pub time_code_preamble_field: TimeCodePreambleField<'a>,
    pub time_specification_field: TimeSpecificationField<'a>,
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
            Err(time_code_preamble_field_error) => return Err(CcsdsCalendarSegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error)),
        };

        let time_specification_field = match TimeSpecificationField::new(time_specification_field_buffer, time_code_preamble_field.calendar_variation_flag(), time_code_preamble_field.resolution()) {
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
    use crate::ccsds_calendar_segmented_time_code::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCode;
    use crate::ccsds_calendar_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

    #[test]
    fn reads_time_code() {
        let buffer = [0b0101_0001, 0x19, 0x88, 0x01, 0x18, 0x17, 0x20, 0x43, 0x12];

        match CcsdsCalendarSegmentedTimeCode::new(&buffer) {
            Ok(ccsds_calendar_segmented_time_code) => {
                assert_eq!(ccsds_calendar_segmented_time_code.time_specification_field.year(), Ok(1988));
                assert_eq!(ccsds_calendar_segmented_time_code.time_specification_field.subsecond(0), Ok(12));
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
}
