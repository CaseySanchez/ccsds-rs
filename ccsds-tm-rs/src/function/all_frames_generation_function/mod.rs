pub mod all_frames_generation_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tm_transfer_frame::frame_error_control_field::FrameErrorControlFieldError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllFramesGenerationFunctionError {
    InvalidTransferFrameLength,
    InvalidTransferFrameBufferLength,
    ManagedParametersError(ManagedParametersError),
    FrameErrorControlFieldError(FrameErrorControlFieldError),
}
