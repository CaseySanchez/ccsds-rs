pub mod time_code_preamble_field;
pub mod time_specification_field;
pub mod agency_defined_time_code;
pub mod agency_defined_time_code_mut;

use crate::agency_defined_time_code::time_code_preamble_field::TimeCodePreambleFieldError;
use crate::agency_defined_time_code::time_specification_field::TimeSpecificationFieldError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgencyDefinedTimeCodeError {
    InvalidLength,
    TimeCodePreambleFieldError(TimeCodePreambleFieldError),
    TimeSpecificationFieldError(TimeSpecificationFieldError),
}
