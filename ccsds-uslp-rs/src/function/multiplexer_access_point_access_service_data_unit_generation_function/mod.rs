pub mod multiplexer_access_point_access_service_data_unit_generation_function;

use crate::function::TransferFrameDataFieldConstructionError;
use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError {
    UnmanagedMultiplexerAccessPointChannel,
    InvalidBufferLength,
    InvalidServiceDataUnitLength,
    ManagedParametersError(ManagedParametersError),
    TransferFrameDataFieldConstructionError(TransferFrameDataFieldConstructionError),
}
