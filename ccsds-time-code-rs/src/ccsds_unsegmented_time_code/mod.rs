pub mod time_code_preamble_field;
pub mod time_specification_field;
pub mod ccsds_unsegmented_time_code;
pub mod ccsds_unsegmented_time_code_mut;

use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
use crate::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field_length;
use crate::ccsds_unsegmented_time_code::time_specification_field::TimeSpecificationFieldError;
use crate::time_code_field::time_code_preamble_field::time_code_preamble_field_octet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CcsdsUnsegmentedTimeCodeError {
    InvalidLength,
    TimeCodePreambleFieldError(TimeCodePreambleFieldError),
    TimeSpecificationFieldError(TimeSpecificationFieldError),
}

/// CCSDS 301.0-B-4 - 3.2 CCSDS Unsegmented Time Code (CUC)
pub(crate) fn time_code_preamble_field_end(buffer: &[u8]) -> Result<usize, CcsdsUnsegmentedTimeCodeError> {
    if buffer.is_empty() {
        return Err(CcsdsUnsegmentedTimeCodeError::InvalidLength);
    }

    let time_code_preamble_field_end = time_code_preamble_field_length(time_code_preamble_field_octet(buffer, 0).time_code_preamble_field_extension());

    if time_code_preamble_field_end > buffer.len() {
        return Err(CcsdsUnsegmentedTimeCodeError::InvalidLength);
    }

    Ok(time_code_preamble_field_end)
}
