pub mod all_frames_generation_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::FrameErrorControlFieldError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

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

/// CCSDS 732.1-B-3 - 4.2.11 All Frames Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllFramesGenerationFunctionInput<'a> {
    TransferFrame { transfer_frame: &'a [u8], repetitions: Option<u32> },
    ExternallyGeneratedTransferFrame { transfer_frame: &'a [u8], repetitions: Option<u32> },
    InsertServiceDataUnit(&'a [u8]),
}
