pub mod transfer_frame_primary_header;
pub mod transfer_frame_data_field;
pub mod frame_error_control_field;
pub mod tc_transfer_frame;
pub mod tc_transfer_frame_mut;

use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FrameErrorControlFieldError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

/// CCSDS 232.0-B-4 - 4.1.2.7 Frame Length
pub const TC_TRANSFER_FRAME_MAXIMUM_LENGTH: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TcTransferFrameError {
    InvalidLength,
    InvalidFrameLength,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    TransferFrameDataFieldError(TransferFrameDataFieldError),
    FrameErrorControlFieldError(FrameErrorControlFieldError),
}
