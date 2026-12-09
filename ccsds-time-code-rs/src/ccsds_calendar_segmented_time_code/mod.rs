pub mod time_code_preamble_field;
pub mod time_specification_field;
pub mod ccsds_calendar_segmented_time_code;
pub mod ccsds_calendar_segmented_time_code_mut;

use crate::ccsds_calendar_segmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
use crate::ccsds_calendar_segmented_time_code::time_specification_field::TimeSpecificationFieldError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CcsdsCalendarSegmentedTimeCodeError {
    InvalidLength,
    TimeCodePreambleFieldError(TimeCodePreambleFieldError),
    TimeSpecificationFieldError(TimeSpecificationFieldError),
}
