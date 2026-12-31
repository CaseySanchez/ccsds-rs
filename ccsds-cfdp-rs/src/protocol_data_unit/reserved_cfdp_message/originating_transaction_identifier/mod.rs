pub mod originating_transaction_identifier;
pub mod originating_transaction_identifier_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginatingTransactionIdentifierError {
    InvalidLength,
    LengthMismatch,
    InvalidReservedForFutureUse,
    InvalidLengthOfEntityIdentifier,
    InvalidLengthOfTransactionSequenceNumber,
}

pub const ORIGINATING_TRANSACTION_IDENTIFIER_MINIMUM_LENGTH: usize = 3;
pub const ORIGINATING_TRANSACTION_IDENTIFIER_MAXIMUM_LENGTH: usize = 17;

pub const LENGTH_OF_ENTITY_IDENTIFIER_MINIMUM: u8 = 1;
pub const LENGTH_OF_ENTITY_IDENTIFIER_MAXIMUM: u8 = 8;

pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM: u8 = 1;
pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM: u8 = 8;
