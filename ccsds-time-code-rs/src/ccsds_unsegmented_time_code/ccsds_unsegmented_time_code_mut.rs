pub use crate::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
pub use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;
pub use crate::ccsds_unsegmented_time_code::time_specification_field::time_specification_field_mut::TimeSpecificationFieldMut;

use crate::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCode;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field_end;

/// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
pub struct CcsdsUnsegmentedTimeCodeMut<'a> {
    pub time_code_preamble_field: TimeCodePreambleFieldMut<'a>,
    pub time_specification_field: TimeSpecificationFieldMut<'a>,
}

impl<'a> CcsdsUnsegmentedTimeCodeMut<'a> {
    /// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, CcsdsUnsegmentedTimeCodeError> {
        let (basic_time_unit_length, fractional_time_unit_length) = match CcsdsUnsegmentedTimeCode::new(buffer) {
            Ok(ccsds_unsegmented_time_code) => (ccsds_unsegmented_time_code.time_code_preamble_field.basic_time_unit_length(), ccsds_unsegmented_time_code.time_code_preamble_field.fractional_time_unit_length()),
            Err(ccsds_unsegmented_time_code_error) => return Err(ccsds_unsegmented_time_code_error),
        };

        let time_code_preamble_field_end = match time_code_preamble_field_end(buffer) {
            Ok(time_code_preamble_field_end) => time_code_preamble_field_end,
            Err(ccsds_unsegmented_time_code_error) => return Err(ccsds_unsegmented_time_code_error),
        };

        let (time_code_preamble_field_buffer, time_specification_field_buffer) = match buffer.split_at_mut_checked(time_code_preamble_field_end) {
            Some(buffers) => buffers,
            None => return Err(CcsdsUnsegmentedTimeCodeError::InvalidLength),
        };

        let time_code_preamble_field = match TimeCodePreambleFieldMut::new(time_code_preamble_field_buffer) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(time_code_preamble_field_error) => return Err(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error)),
        };

        let time_specification_field = match TimeSpecificationFieldMut::new(time_specification_field_buffer, basic_time_unit_length, fractional_time_unit_length) {
            Ok(time_specification_field) => time_specification_field,
            Err(time_specification_field_error) => return Err(CcsdsUnsegmentedTimeCodeError::TimeSpecificationFieldError(time_specification_field_error)),
        };

        Ok(Self {
            time_code_preamble_field,
            time_specification_field,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
    use crate::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code_mut::CcsdsUnsegmentedTimeCodeMut;

    #[test]
    fn writes_time_specification_field_in_place() {
        let mut buffer = [0b0001_0101, 0x00, 0x00, 0x00];

        match CcsdsUnsegmentedTimeCodeMut::new(&mut buffer) {
            Ok(mut ccsds_unsegmented_time_code) => {
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field.set_basic_time_unit(0x1234), Ok(()));
                assert_eq!(ccsds_unsegmented_time_code.time_specification_field.set_fractional_time_unit(0x56), Ok(()));
            },
            Err(ccsds_unsegmented_time_code_error) => panic!("invalid time code: {:?}", ccsds_unsegmented_time_code_error),
        }

        assert_eq!(buffer, [0b0001_0101, 0x12, 0x34, 0x56]);
    }

    #[test]
    fn rejects_invalid_time_code() {
        assert_eq!(CcsdsUnsegmentedTimeCodeMut::new(&mut []).err(), Some(CcsdsUnsegmentedTimeCodeError::InvalidLength));
    }
}
