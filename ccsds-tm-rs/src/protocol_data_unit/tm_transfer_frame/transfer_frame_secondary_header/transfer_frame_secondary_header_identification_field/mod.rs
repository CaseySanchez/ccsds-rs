pub mod transfer_frame_secondary_header_identification_field;
pub mod transfer_frame_secondary_header_identification_field_mut;

/// CCSDS 132.0-B-3 - 4.1.3.2.1 General
pub const TRANSFER_FRAME_SECONDARY_HEADER_IDENTIFICATION_FIELD_LENGTH: usize = 1;

/// CCSDS 132.0-B-3 - 4.1.3.2.2 Transfer Frame Secondary Header Version Number
pub const TRANSFER_FRAME_SECONDARY_HEADER_VERSION_NUMBER_VERSION_1: u8 = 0b00;

/// CCSDS 132.0-B-3 - 4.1.3.2.2 Transfer Frame Secondary Header Version Number
pub const TRANSFER_FRAME_SECONDARY_HEADER_VERSION_NUMBER_MAXIMUM: u8 = 0b11;

/// CCSDS 132.0-B-3 - 4.1.3.2.3 Transfer Frame Secondary Header Length
pub const TRANSFER_FRAME_SECONDARY_HEADER_LENGTH_MAXIMUM: u8 = 0b11_1111;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameSecondaryHeaderIdentificationFieldError {
    InvalidLength,
    InvalidTransferFrameSecondaryHeaderVersionNumber,
    InvalidTransferFrameSecondaryHeaderLength,
}
