pub mod security_log;

/// CCSDS 355.1-B-1 - 5.6.1.3.3.2 Dump Log Reply PDU
pub const EVENT_MESSAGE_FIELD_LENGTH_MINIMUM: usize = 1;

/// CCSDS 355.1-B-1 - 5.6.1.3.3.2 Dump Log Reply PDU
pub const EVENT_MESSAGE_FIELD_LENGTH_MAXIMUM: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityLogError {
    InvalidEventMessageTagLength,
    InvalidEventMessageLengthLength,
    InvalidEventMessageTag,
    InvalidEventMessageLength,
    InsufficientRemainingSpace,
}
