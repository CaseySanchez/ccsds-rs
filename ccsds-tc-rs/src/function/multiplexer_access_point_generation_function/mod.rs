pub mod multiplexer_access_point_generation_function;

use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointGenerationFunctionError {
    ManagedParametersError(ManagedParametersError),
    InvalidDataFieldContent,
    UnmanagedServiceAccessPoint,
    InvalidMultiplexerAccessPointServiceDataUnitLength,
    SegmentationProhibited,
}
