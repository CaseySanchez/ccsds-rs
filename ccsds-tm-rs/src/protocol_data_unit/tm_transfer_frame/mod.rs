pub mod transfer_frame_primary_header;
pub mod transfer_frame_secondary_header;
pub mod transfer_frame_data_field;
pub mod operational_control_field;
pub mod frame_error_control_field;
pub mod tm_transfer_frame;
pub mod tm_transfer_frame_mut;

use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::FrameErrorControlFieldError;
use crate::protocol_data_unit::tm_transfer_frame::operational_control_field::OperationalControlFieldError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_secondary_header::TransferFrameSecondaryHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TmTransferFrameError {
    InvalidLength,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    TransferFrameSecondaryHeaderError(TransferFrameSecondaryHeaderError),
    OperationalControlFieldError(OperationalControlFieldError),
    FrameErrorControlFieldError(FrameErrorControlFieldError),
}
