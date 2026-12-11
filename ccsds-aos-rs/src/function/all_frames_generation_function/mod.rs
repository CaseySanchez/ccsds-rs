pub mod all_frames_generation_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::FrameErrorControlFieldError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllFramesGenerationFunctionError {
    InvalidTransferFrameLength,
    InvalidTransferFrameBufferLength,
    InvalidInsertServiceDataUnitLength,
    MissingInsertServiceDataUnit,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    FrameErrorControlFieldError(FrameErrorControlFieldError),
}

/// CCSDS 732.0-B-5 - 4.2.7 All Frames Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllFramesGenerationFunctionInput<'a> {
    TransferFrame(&'a [u8]),
    ExternallyGeneratedTransferFrame(&'a [u8]),
    InsertServiceDataUnit(&'a [u8]),
}
