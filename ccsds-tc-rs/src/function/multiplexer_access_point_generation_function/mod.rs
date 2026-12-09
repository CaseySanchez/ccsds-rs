pub mod multiplexer_access_point_generation_function;

use core::convert::Infallible;

use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointGenerationFunctionError<FrameOperationProcedureError = Infallible, ApplySecurityError = Infallible, SenderError = Infallible> {
    UnmanagedServiceAccessPoint,
    InvalidMultiplexerAccessPointServiceDataUnitLength,
    SegmentationProhibited,
    VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError<FrameOperationProcedureError, ApplySecurityError, SenderError>),
}
