pub mod frame_data_unit;
pub mod control_command;
pub mod transfer_frame_data_field;
pub mod transfer_frame_data_field_mut;

use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::control_command::ControlCommandError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::FrameDataUnitError;

/// CCSDS 232.0-B-4 - 4.1.3.1 General
pub const TRANSFER_FRAME_DATA_FIELD_MAXIMUM_LENGTH: usize = 1019;

/// CCSDS 232.0-B-4 - 4.1.3.1 General
pub const TRANSFER_FRAME_DATA_FIELD_MAXIMUM_LENGTH_WITH_FRAME_ERROR_CONTROL_FIELD: usize = 1017;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferFrameDataFieldError {
    InvalidLength,
    FrameDataUnitError(FrameDataUnitError),
    ControlCommandError(ControlCommandError),
}
