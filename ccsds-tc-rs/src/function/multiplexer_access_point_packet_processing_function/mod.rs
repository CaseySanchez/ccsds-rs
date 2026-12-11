pub mod multiplexer_access_point_packet_processing_function;

use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointPacketProcessingFunctionError {
    ManagedParametersError(ManagedParametersError),
    InvalidDataFieldContent,
    UnmanagedServiceAccessPoint,
    InvalidPacketVersionNumber,
    InvalidPacketLength,
    SegmentationProhibited,
}
