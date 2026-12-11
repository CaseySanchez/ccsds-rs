pub mod master_channel_identifier;
pub mod master_channel_identifier_mut;

/// CCSDS 132.0-B-3 - 4.1.2.2.1 General
pub const MASTER_CHANNEL_IDENTIFIER_LENGTH: usize = 2;

/// CCSDS 132.0-B-3 - 4.1.2.2.2 Transfer Frame Version Number
pub const TRANSFER_FRAME_VERSION_NUMBER_VERSION_1: u8 = 0b00;

/// CCSDS 132.0-B-3 - 4.1.2.2.2 Transfer Frame Version Number
pub const TRANSFER_FRAME_VERSION_NUMBER_MAXIMUM: u8 = 0b11;

/// CCSDS 132.0-B-3 - 4.1.2.2.3 Spacecraft Identifier
pub const SPACECRAFT_IDENTIFIER_MAXIMUM: u16 = 0b11_1111_1111;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelIdentifierError {
    InvalidLength,
    InvalidTransferFrameVersionNumber,
    InvalidSpacecraftIdentifier,
}
