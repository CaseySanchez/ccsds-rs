pub mod transfer_frame_data_field_header;
pub mod transfer_frame_data_field;
pub mod transfer_frame_data_field_mut;
pub mod linear_feedback_shift_register;

use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataFieldHeaderError;

/// CCSDS 732.1-B-3 - 4.1.4.1 General
pub const TRANSFER_FRAME_DATA_FIELD_LENGTH_MINIMUM: usize = 1;

/// CCSDS 732.1-B-3 - 4.1.4.1 General
pub const TRANSFER_FRAME_DATA_FIELD_LENGTH_MAXIMUM: usize = 65529;

/// CCSDS 732.1-B-3 - 4.1.4.1 General
pub const LINEAR_FEEDBACK_SHIFT_REGISTER_SEED: u32 = 0xFFFF_FFFF;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameDataFieldError {
    InvalidLength,
    TransferFrameDataFieldHeaderError(TransferFrameDataFieldHeaderError),
}
