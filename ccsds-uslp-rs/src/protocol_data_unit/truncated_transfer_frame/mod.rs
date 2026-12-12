pub mod truncated_transfer_frame_primary_header;
pub mod truncated_transfer_frame;
pub mod truncated_transfer_frame_mut;

use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeaderError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;

/// CCSDS 732.1-B-3 - D1.3.2 Truncated Transfer Frame Length
pub const TRUNCATED_TRANSFER_FRAME_LENGTH_MINIMUM: usize = 6;

/// CCSDS 732.1-B-3 - D1.3.2 Truncated Transfer Frame Length
pub const TRUNCATED_TRANSFER_FRAME_LENGTH_MAXIMUM: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TruncatedTransferFrameError {
    InvalidLength,
    TruncatedTransferFramePrimaryHeaderError(TruncatedTransferFramePrimaryHeaderError),
    TransferFrameDataFieldError(TransferFrameDataFieldError),
}
