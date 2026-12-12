pub mod multiplexer_access_point_access_service_data_unit_extraction_function;

use crate::function::TransferFrameDataFieldExtractionError;
use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError {
    UnmanagedMultiplexerAccessPointChannel,
    ManagedParametersError(ManagedParametersError),
    TransferFrameDataFieldExtractionError(TransferFrameDataFieldExtractionError),
}
