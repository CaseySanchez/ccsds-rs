pub mod time_code_preamble_field;
pub mod time_specification_field;
pub mod ccsds_unsegmented_time_code;
pub mod ccsds_unsegmented_time_code_mut;

use crate::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CcsdsUnsegmentedTimeCodeError {
    InvalidLength,
    TimeCodePreambleFieldError(TimeCodePreambleFieldError),
}

