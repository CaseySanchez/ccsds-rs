pub mod multiplexer_access_point_packet_extraction_function;

use core::convert::Infallible;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointPacketExtractionFunctionError<UserError = Infallible> {
    ReassemblyBufferUnavailable,
    InvalidPacketLength,
    UserError(UserError),
}
