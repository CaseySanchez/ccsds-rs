pub mod self_delimiting_numeric_value;

/// RFC 5050 - 4.1 Self-Delimiting Numeric Values (SDNVs)
pub const SELF_DELIMITING_NUMERIC_VALUE_MINIMUM_LENGTH: usize = 1;

/// RFC 5050 - 4.1 Self-Delimiting Numeric Values (SDNVs)
pub const SELF_DELIMITING_NUMERIC_VALUE_MAXIMUM_LENGTH: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelfDelimitingNumericValueError {
    InvalidLength,
    ValueOverflow,
}
