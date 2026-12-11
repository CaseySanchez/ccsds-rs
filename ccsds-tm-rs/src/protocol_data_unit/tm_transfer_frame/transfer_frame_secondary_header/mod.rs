pub mod transfer_frame_secondary_header_identification_field;
pub mod transfer_frame_secondary_header;
pub mod transfer_frame_secondary_header_mut;

use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::transfer_frame_secondary_header_identification_field::TransferFrameSecondaryHeaderIdentificationFieldError;

/// CCSDS 132.0-B-3 - 4.1.3.1 General
pub const TRANSFER_FRAME_SECONDARY_HEADER_MINIMUM_LENGTH: usize = 2;

/// CCSDS 132.0-B-3 - 4.1.3.1 General
pub const TRANSFER_FRAME_SECONDARY_HEADER_MAXIMUM_LENGTH: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameSecondaryHeaderError {
    InvalidLength,
    InvalidTransferFrameSecondaryHeaderLength,
    TransferFrameSecondaryHeaderIdentificationFieldError(TransferFrameSecondaryHeaderIdentificationFieldError),
}
