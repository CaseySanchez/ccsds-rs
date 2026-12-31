pub mod remote_resume_response;
pub mod remote_resume_response_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteResumeResponseError {
    InvalidLength,
    LengthMismatch,
    InvalidSpare,
    InvalidLengthOfEntityIdentifier,
    InvalidLengthOfTransactionSequenceNumber,
}

pub const REMOTE_RESUME_RESPONSE_MINIMUM_LENGTH: usize = 4;
pub const REMOTE_RESUME_RESPONSE_MAXIMUM_LENGTH: usize = 18;

pub const LENGTH_OF_ENTITY_IDENTIFIER_MINIMUM: u8 = 1;
pub const LENGTH_OF_ENTITY_IDENTIFIER_MAXIMUM: u8 = 8;

pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM: u8 = 1;
pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM: u8 = 8;
