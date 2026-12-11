pub mod sending_end;

use core::convert::Infallible;

use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
use crate::function::multiplexer_access_point_generation_function::MultiplexerAccessPointGenerationFunctionError;
use crate::function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunctionError;
use crate::function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunctionError;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
use crate::function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunctionError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendingEndError<ApplySecurityError = Infallible, ChannelCodingError = Infallible, UserError = Infallible> {
    UnmanagedServiceAccessPoint,
    TransferFrameBufferTooSmall,
    MultiplexerAccessPointPacketProcessingFunctionError(MultiplexerAccessPointPacketProcessingFunctionError),
    MultiplexerAccessPointGenerationFunctionError(MultiplexerAccessPointGenerationFunctionError),
    MultiplexerAccessPointMultiplexingFunctionError(MultiplexerAccessPointMultiplexingFunctionError),
    VirtualChannelPacketProcessingFunctionError(VirtualChannelPacketProcessingFunctionError),
    VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError<ApplySecurityError>),
    VirtualChannelMultiplexingFunctionError(VirtualChannelMultiplexingFunctionError),
    MasterChannelMultiplexingFunctionError(MasterChannelMultiplexingFunctionError),
    AllFramesGenerationFunctionError(AllFramesGenerationFunctionError),
    ChannelCodingError(ChannelCodingError),
    UserError(UserError),
}
