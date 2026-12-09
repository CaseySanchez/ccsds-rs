pub mod read_request;
pub mod read_indication;
pub mod write_request;
pub mod read_modify_write_request;
pub mod memory_access_result_indication;
pub mod memory_access_service_provider;

use core::convert::Infallible;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadModifyWriteError {
    LengthMismatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryAccessServiceProviderError<SenderError = Infallible, UserError = Infallible> {
    UnmanagedServiceAccessPointAddress,
    SenderError(SenderError),
    UserError(UserError),
}

/// CCSDS 852.0-M-1 - 3.1 Service Parameters
pub trait MemoryAccessServiceParameters {
    /// CCSDS 852.0-M-1 - 3.1.2 Memory Access Service Access Point Address
    type MemoryAccessServiceAccessPointAddress;

    /// CCSDS 852.0-M-1 - 3.1.3 Destination Address
    type DestinationAddress;

    /// CCSDS 852.0-M-1 - 3.1.4 Transaction Identifier
    type TransactionIdentifier;

    /// CCSDS 852.0-M-1 - 3.1.5 Memory ID
    type MemoryIdentifier;

    /// CCSDS 852.0-M-1 - 3.1.6 Start Memory Address
    type MemoryAddress;

    /// CCSDS 852.0-M-1 - 3.1.7 Size
    type Size;

    /// CCSDS 852.0-M-1 - 3.1.10 Channel
    type Channel;

    /// CCSDS 852.0-M-1 - 3.1.11 Priority
    type Priority;

    /// CCSDS 852.0-M-1 - 3.1.13 Authorisation
    type Authorization;

    /// CCSDS 852.0-M-1 - 3.1.15 Result Metadata
    type ResultMetadata;
}

#[cfg(test)]
pub(crate) mod test {
    use crate::service::memory_access_service::MemoryAccessServiceParameters;

    pub(crate) struct TestParameters;

    impl MemoryAccessServiceParameters for TestParameters {
        type MemoryAccessServiceAccessPointAddress = u8;
        type DestinationAddress = u8;
        type TransactionIdentifier = u16;
        type MemoryIdentifier = u8;
        type MemoryAddress = u32;
        type Size = u32;
        type Channel = u8;
        type Priority = u8;
        type Authorization = u32;
        type ResultMetadata = u8;
    }
}
