pub mod multiplexer_access_point_demultiplexing_function;

use crate::function::managed_parameters::ManagedParametersError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointDemultiplexingFunctionError {
    MultiplexerAccessPointChannelsAbsent,
    UnmanagedVirtualChannel,
    ManagedParametersError(ManagedParametersError),
}

/// CCSDS 732.1-B-3 - 4.3.5 MAP Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceAccessPoint {
    MultiplexerAccessPointPacketExtractionFunction,
    MultiplexerAccessPointAccessServiceDataUnitExtractionFunction,
    MultiplexerAccessPointOctetStreamExtractionFunction,
}
