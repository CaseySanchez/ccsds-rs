pub mod truncated_transfer_frame_primary_header;
pub mod truncated_transfer_frame_primary_header_mut;

/// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
pub const TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TruncatedTransferFramePrimaryHeaderError {
    InvalidLength,
    InvalidTransferFrameVersionNumber,
    InvalidVirtualChannelIdentifier,
    InvalidMultiplexerAccessPointIdentifier,
    InvalidEndOfFramePrimaryHeaderFlag,
}
