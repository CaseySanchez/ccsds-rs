pub mod transaction_sequence_number;
pub mod transaction_sequence_number_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionSequenceNumberError {
    InvalidLength,
    InvalidValue,
}

pub const TRANSACTION_SEQUENCE_NUMBER_MINIMUM_LENGTH: usize = 1;
pub const TRANSACTION_SEQUENCE_NUMBER_MAXIMUM_LENGTH: usize = 8;
