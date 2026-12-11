pub mod all_frames_generation_function;

use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllFramesGenerationFunctionError {
    ManagedParametersError(ManagedParametersError),
    InvalidTransferFrameLength,
    InvalidRepetitions,
}
