pub use crate::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCodeError;
pub use crate::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;
pub use crate::ccsds_day_segmented_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;

/// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
pub struct CcsdsDaySegmentedTimeCodeMut<'a> {
    pub time_code_preamble_field: TimeCodePreambleFieldMut<'a>,
    pub time_specification_field: TimeSpecificationFieldMut<'a>,
}

impl<'a> CcsdsDaySegmentedTimeCodeMut<'a> {
    /// CCSDS 301.0-B-4 - 3.3 CCSDS Day Segmented Time Code (CDS)
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, CcsdsDaySegmentedTimeCodeError> {
        let (time_code_preamble_field_buffer, time_specification_field_buffer) = match buffer.split_at_mut_checked(TIME_CODE_PREAMBLE_FIELD_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(CcsdsDaySegmentedTimeCodeError::InvalidLength),
        };

        let time_code_preamble_field = match TimeCodePreambleFieldMut::new(time_code_preamble_field_buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(time_code_preamble_field_error) => return Err(CcsdsDaySegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error)),
        };

        let time_specification_field = match TimeSpecificationFieldMut::new(time_specification_field_buffer, time_code_preamble_field.length_of_day_segment(), time_code_preamble_field.length_of_submillisecond_segment()) {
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
    use crate::ccsds_day_segmented_time_code::ccsds_day_segmented_time_code_mut::CcsdsDaySegmentedTimeCodeMut;
    use crate::ccsds_day_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
    use crate::ccsds_day_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

    #[test]
    fn writes_time_specification_field_in_place() {
        let mut buffer = [0b0100_0000, 0, 0, 0, 0, 0, 0];

        match CcsdsDaySegmentedTimeCodeMut::new(&mut buffer) {
            Ok(mut ccsds_day_segmented_time_code) => {
                assert_eq!(ccsds_day_segmented_time_code.time_specification_field.set_day(21_915), Ok(()));
                assert_eq!(ccsds_day_segmented_time_code.time_specification_field.set_millisecond_of_day(1), Ok(()));
            },
            Err(ccsds_day_segmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_day_segmented_time_code_error),
        }

        assert_eq!(buffer, [0b0100_0000, 0x55, 0x9B, 0x00, 0x00, 0x00, 0x01]);
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(CcsdsDaySegmentedTimeCodeMut::new(&mut []).err(), Some(CcsdsDaySegmentedTimeCodeError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_time_code_through_mutable_view() {
        assert_eq!(CcsdsDaySegmentedTimeCodeMut::new(&mut []).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::InvalidLength));
        assert_eq!(CcsdsDaySegmentedTimeCodeMut::new(&mut [0b0101_0000, 0, 0, 0, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::TimeCodePreambleFieldError(TimeCodePreambleFieldError::InvalidTimeCodeIdentification)));
        assert_eq!(CcsdsDaySegmentedTimeCodeMut::new(&mut [0b0100_0000, 0, 0, 0, 0, 0]).and_then(|view| view.validate()).err(), Some(CcsdsDaySegmentedTimeCodeError::TimeSpecificationFieldError(TimeSpecificationFieldError::InvalidLength)));
    }
}
