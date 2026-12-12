pub mod multiplexer_access_point_packet_extraction_function;

use crate::function::TransferFrameDataFieldExtractionError;
use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointPacketExtractionFunctionError {
    UnmanagedMultiplexerAccessPointChannel,
    ManagedParametersError(ManagedParametersError),
    TransferFrameDataFieldExtractionError(TransferFrameDataFieldExtractionError),
}
