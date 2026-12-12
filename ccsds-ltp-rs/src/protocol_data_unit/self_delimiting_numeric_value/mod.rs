pub mod self_delimiting_numeric_value;

/// RFC 5326 - 2 Terminology
pub const SELF_DELIMITING_NUMERIC_VALUE_MINIMUM_LENGTH: usize = 1;

/// RFC 5326 - 2 Terminology
pub const SELF_DELIMITING_NUMERIC_VALUE_MAXIMUM_LENGTH: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelfDelimitingNumericValueError {
    InvalidLength,
    ValueOverflow,
}
