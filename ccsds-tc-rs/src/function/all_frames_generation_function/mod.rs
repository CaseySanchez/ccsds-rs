pub mod all_frames_generation_function;

use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllFramesGenerationFunctionError<SenderError> {
    ManagedParametersError(ManagedParametersError),
    InvalidTransferFrameLength,
    InvalidRepetitions,
    SenderError(SenderError),
}
