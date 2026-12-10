pub use crate::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCodeError;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
pub use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field::TimeSpecificationField;

use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;

/// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
pub struct CcsdsDaySegmentedTimeCode<'a> {
    pub time_code_preamble_field: TimeCodePreambleField<'a>,
    pub time_specification_field: TimeSpecificationField<'a>,
}

impl<'a> CcsdsDaySegmentedTimeCode<'a> {
    /// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
    pub fn new(buffer: &'a [u8]) -> Result<Self, CcsdsDaySegmentedTimeCodeError> {
        let (time_code_preamble_field_buffer, time_specification_field_buffer) = match buffer.split_at_checked(TIME_CODE_PREAMBLE_FIELD_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(CcsdsDaySegmentedTimeCodeError::InvalidLength),
        };

        let time_code_preamble_field = match TimeCodePreambleField::new(time_code_preamble_field_buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(time_code_preamble_field_error) => return Err(CcsdsDaySegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error)),
        };

        let time_specification_field = match TimeSpecificationField::new(time_specification_field_buffer, time_code_preamble_field.length_of_day_segment(), time_code_preamble_field.length_of_submillisecond_segment()) {
            Ok(time_specification_field) => time_specification_field,
            Err(time_specification_field_error) => return Err(CcsdsDaySegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error)),
        };

        Ok(Self {
            time_code_preamble_field,
            time_specification_field,
        })
    }

    /// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
    pub fn validate(&self) -> Result<(), CcsdsDaySegmentedTimeCodeError> {
        if let Err(time_code_preamble_field_error) = self.time_code_preamble_field.validate() {
            return Err(CcsdsDaySegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error));
        }

        if let Err(time_specification_field_error) = self.time_specification_field.validate() {
            return Err(CcsdsDaySegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error));
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCodeError;
    use crate::ccsds_day_segmented_time_code::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCode;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::ccsds_day_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

    #[test]
    fn reads_time_code() {
        let buffer = [0b0100_0001, 0x00, 0x02, 0x00, 0x00, 0x03, 0xE8, 0x00, 0x07];

        match CcsdsDaySegmentedTimeCode::new(&buffer) {
            Ok(ccsds_day_segmented_time_code) => {
                assert_eq!(ccsds_day_segmented_time_code.time_specification_field.day(), 2);
                assert_eq!(ccsds_day_segmented_time_code.time_specification_field.millisecond_of_day(), 1000);
                assert_eq!(ccsds_day_segmented_time_code.time_specification_field.submillisecond_of_millisecond(), Some(7));
            },
            Err(ccsds_day_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_day_segmented_time_code_error),
        }
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(CcsdsDaySegmentedTimeCode::new(&[]).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsDaySegmentedTimeCode::new(&[0b0101_0000, 0, 0, 0, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::TimeCodePreambleFieldError(TimeCodePreambleFieldError::InvalidTimeCodeIdentification)));
        assert_eq!(CcsdsDaySegmentedTimeCode::new(&[0b0100_0000, 0, 0, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::TimeSpecificationFieldError(TimeSpecificationFieldError::InvalidLength)));
    }
}
