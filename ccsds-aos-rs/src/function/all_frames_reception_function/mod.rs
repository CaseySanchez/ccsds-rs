pub mod all_frames_reception_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::aos_transfer_frame::AosTransferFrameError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllFramesReceptionFunctionError {
    InvalidTransferFrameLength,
    MissingInsertZone,
    DetectedError,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    AosTransferFrameError(AosTransferFrameError),
}
