pub mod all_frames_reception_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeaderError;
use crate::protocol_data_unit::uslp_transfer_frame::UslpTransferFrameError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllFramesReceptionFunctionError {
    ManagedParametersError(ManagedParametersError),
    UnexpectedTransferFrameVersionNumber,
    UnexpectedMasterChannelIdentifier,
    InconsistentTransferFramePrimaryHeader,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    TruncatedTransferFramePrimaryHeaderError(TruncatedTransferFramePrimaryHeaderError),
    UslpTransferFrameError(UslpTransferFrameError),
    FrameErrorControlFieldMismatch,
}
