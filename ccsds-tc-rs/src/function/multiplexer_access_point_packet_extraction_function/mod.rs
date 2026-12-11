pub mod multiplexer_access_point_packet_extraction_function;

use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointPacketExtractionFunctionError {
    ManagedParametersError(ManagedParametersError),
    InvalidDataFieldContent,
    ReassemblyBufferTooSmall,
    UnmanagedServiceAccessPoint,
    InvalidPacketLength,
}
