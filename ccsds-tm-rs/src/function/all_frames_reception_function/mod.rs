pub mod all_frames_reception_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllFramesReceptionFunctionError {
    InvalidTransferFrameLength,
    DetectedError,
    ManagedParametersError(ManagedParametersError),
    TmTransferFrameError(TmTransferFrameError),
}
