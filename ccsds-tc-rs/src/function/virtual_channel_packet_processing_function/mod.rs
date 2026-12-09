pub mod virtual_channel_packet_processing_function;

use core::convert::Infallible;

use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelPacketProcessingFunctionError<FrameOperationProcedureError = Infallible, ApplySecurityError = Infallible, SenderError = Infallible> {
    UnmanagedServiceAccessPoint,
    InvalidPacketVersionNumber,
    InvalidPacketLength,
    VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError<FrameOperationProcedureError, ApplySecurityError, SenderError>),
}
