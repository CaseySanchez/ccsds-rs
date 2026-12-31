pub mod remote_resume_request;
pub mod remote_resume_request_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteResumeRequestError {
    InvalidLength,
    LengthMismatch,
    InvalidReservedForFutureUse,
    InvalidLengthOfEntityIdentifier,
    InvalidLengthOfTransactionSequenceNumber,
}

pub const REMOTE_RESUME_REQUEST_MINIMUM_LENGTH: usize = 3;
pub const REMOTE_RESUME_REQUEST_MAXIMUM_LENGTH: usize = 17;

pub const LENGTH_OF_ENTITY_IDENTIFIER_MINIMUM: u8 = 1;
pub const LENGTH_OF_ENTITY_IDENTIFIER_MAXIMUM: u8 = 8;

pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM: u8 = 1;
pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM: u8 = 8;
