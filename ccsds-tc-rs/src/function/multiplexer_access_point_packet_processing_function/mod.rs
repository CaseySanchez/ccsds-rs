pub mod multiplexer_access_point_packet_processing_function;

use core::convert::Infallible;

use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointPacketProcessingFunctionError<FrameOperationProcedureError = Infallible, ApplySecurityError = Infallible, SenderError = Infallible> {
    UnmanagedServiceAccessPoint,
    InvalidPacketVersionNumber,
    InvalidPacketLength,
    SegmentationProhibited,
    VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError<FrameOperationProcedureError, ApplySecurityError, SenderError>),
}
