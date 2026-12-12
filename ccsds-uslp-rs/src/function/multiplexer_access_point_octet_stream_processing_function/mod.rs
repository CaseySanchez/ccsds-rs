pub mod multiplexer_access_point_octet_stream_processing_function;

use crate::function::TransferFrameDataFieldConstructionError;
use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointOctetStreamProcessingFunctionError {
    UnmanagedMultiplexerAccessPointChannel,
    InvalidOctetStreamDataLength,
    ManagedParametersError(ManagedParametersError),
    TransferFrameDataFieldConstructionError(TransferFrameDataFieldConstructionError),
}
