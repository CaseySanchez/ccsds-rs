pub mod transfer_frame_primary_header;
pub mod transfer_frame_insert_zone;
pub mod transfer_frame_data_field;
pub mod operational_control_field;
pub mod frame_error_control_field;
pub mod uslp_transfer_frame;
pub mod uslp_transfer_frame_mut;

use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::FrameErrorControlFieldError;
use crate::protocol_data_unit::uslp_transfer_frame::operational_control_field::OperationalControlFieldError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_insert_zone::TransferFrameInsertZoneError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

/// CCSDS 732.1-B-3 - 4.1.2.7 Frame Length
pub const TRANSFER_FRAME_LENGTH_MAXIMUM: usize = 65536;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UslpTransferFrameError {
    InvalidLength,
    InvalidFrameLength,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    TransferFrameInsertZoneError(TransferFrameInsertZoneError),
    TransferFrameDataFieldError(TransferFrameDataFieldError),
    OperationalControlFieldError(OperationalControlFieldError),
    FrameErrorControlFieldError(FrameErrorControlFieldError),
}
