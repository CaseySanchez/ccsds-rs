use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod report_acknowledgment_segment;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportAcknowledgmentSegmentError {
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}
