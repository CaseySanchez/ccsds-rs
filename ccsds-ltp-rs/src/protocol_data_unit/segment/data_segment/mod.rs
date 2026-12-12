use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod data_segment;

/// RFC 5326 - 3.2.1 Data Segment (DS)
pub const CHECKPOINT_SERIAL_NUMBER_MINIMUM: u64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataSegmentError {
    InvalidLength,
    InvalidCheckpointSerialNumber,
    InconsistentSerialNumbers,
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}
