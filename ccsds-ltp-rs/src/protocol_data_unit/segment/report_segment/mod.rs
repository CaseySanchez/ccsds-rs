use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod reception_claim;
pub mod reception_claims;
pub mod report_segment;

/// RFC 5326 - 3.2.2 Report Segment (RS)
pub const REPORT_SERIAL_NUMBER_MINIMUM: u64 = 1;

/// RFC 5326 - 3.2.2 Report Segment (RS)
pub const RECEPTION_CLAIM_LENGTH_MINIMUM: u64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportSegmentError {
    InvalidLength,
    InvalidReportSerialNumber,
    InvalidReceptionClaimLength,
    InvalidReceptionClaimOffset,
    InvalidReceptionClaimUpperBound,
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}
