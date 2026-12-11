pub mod transfer_frame_primary_header;
pub mod transfer_frame_insert_zone;
pub mod transfer_frame_data_field;
pub mod operational_control_field;
pub mod frame_error_control_field;
pub mod aos_transfer_frame;
pub mod aos_transfer_frame_mut;

use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::FrameErrorControlFieldError;
use crate::protocol_data_unit::aos_transfer_frame::operational_control_field::OperationalControlFieldError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_insert_zone::TransferFrameInsertZoneError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AosTransferFrameError {
    InvalidLength,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    TransferFrameInsertZoneError(TransferFrameInsertZoneError),
    OperationalControlFieldError(OperationalControlFieldError),
    FrameErrorControlFieldError(FrameErrorControlFieldError),
}
