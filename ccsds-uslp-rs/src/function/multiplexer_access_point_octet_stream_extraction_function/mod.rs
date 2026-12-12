pub mod multiplexer_access_point_octet_stream_extraction_function;

use crate::function::TransferFrameDataFieldExtractionError;
use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointOctetStreamExtractionFunctionError {
    UnmanagedMultiplexerAccessPointChannel,
    ManagedParametersError(ManagedParametersError),
    TransferFrameDataFieldExtractionError(TransferFrameDataFieldExtractionError),
}
