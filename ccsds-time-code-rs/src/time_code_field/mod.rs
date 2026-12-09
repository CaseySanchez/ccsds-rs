pub mod time_code_preamble_field;
pub mod time_code;

use crate::agency_defined_time_code::AgencyDefinedTimeCodeError;
use crate::ccsds_calendar_segmented_time_code::CcsdsCalendarSegmentedTimeCodeError;
use crate::ccsds_day_segmented_time_code::CcsdsDaySegmentedTimeCodeError;
use crate::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCodeError {
    InvalidLength,
    InvalidTimeCodeIdentification,
    CcsdsUnsegmentedTimeCodeError(CcsdsUnsegmentedTimeCodeError),
    CcsdsDaySegmentedTimeCodeError(CcsdsDaySegmentedTimeCodeError),
    CcsdsCalendarSegmentedTimeCodeError(CcsdsCalendarSegmentedTimeCodeError),
    AgencyDefinedTimeCodeError(AgencyDefinedTimeCodeError),
}
