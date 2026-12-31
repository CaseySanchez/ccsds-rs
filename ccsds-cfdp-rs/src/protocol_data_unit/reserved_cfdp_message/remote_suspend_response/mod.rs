pub mod remote_suspend_response;
pub mod remote_suspend_response_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteSuspendResponseError {
    InvalidLength,
    LengthMismatch,
    InvalidSpare,
    InvalidLengthOfEntityIdentifier,
    InvalidLengthOfTransactionSequenceNumber,
}

pub const REMOTE_SUSPEND_RESPONSE_MINIMUM_LENGTH: usize = 4;
pub const REMOTE_SUSPEND_RESPONSE_MAXIMUM_LENGTH: usize = 18;

pub const LENGTH_OF_ENTITY_IDENTIFIER_MINIMUM: u8 = 1;
pub const LENGTH_OF_ENTITY_IDENTIFIER_MAXIMUM: u8 = 8;

pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM: u8 = 1;
pub const LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM: u8 = 8;

pub const SUSPENSION_INDICATOR_NOT_SUSPENDED: u8 = 0;
pub const SUSPENSION_INDICATOR_SUSPENDED: u8 = 1;

/// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuspensionIndicator {
    NotSuspended,
    Suspended,
}

impl TryFrom<u8> for SuspensionIndicator {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    fn try_from(suspension_indicator: u8) -> Result<Self, Self::Error> {
        match suspension_indicator {
            SUSPENSION_INDICATOR_NOT_SUSPENDED => Ok(SuspensionIndicator::NotSuspended),
            SUSPENSION_INDICATOR_SUSPENDED => Ok(SuspensionIndicator::Suspended),
            _ => Err(suspension_indicator),
        }
    }
}

impl From<SuspensionIndicator> for u8 {
    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    fn from(suspension_indicator: SuspensionIndicator) -> u8 {
        match suspension_indicator {
            SuspensionIndicator::NotSuspended => SUSPENSION_INDICATOR_NOT_SUSPENDED,
            SuspensionIndicator::Suspended => SUSPENSION_INDICATOR_SUSPENDED,
        }
    }
}
