pub mod all_frames_reception_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllFramesReceptionFunctionError {
    ManagedParametersError(ManagedParametersError),
    UnexpectedTransferFrameVersionNumber,
    UnexpectedMasterChannelIdentifier,
    InconsistentTransferFramePrimaryHeader,
    TcTransferFrameError(TcTransferFrameError),
    FrameErrorControlFieldMismatch,
}
