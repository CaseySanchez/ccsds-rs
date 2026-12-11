pub mod multiplexer_access_point_demultiplexing_function;

use crate::service::GlobalMultiplexerAccessPointIdentifier;

/// CCSDS 232.0-B-4 - 4.4.3 MAP Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceAccessPoint {
    MultiplexerAccessPointPacketExtractionFunction(GlobalMultiplexerAccessPointIdentifier),
    MultiplexerAccessPointReceptionFunction(GlobalMultiplexerAccessPointIdentifier),
}
