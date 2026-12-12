pub mod sending_end;

use core::convert::Infallible;

use crate::function::TransferFrameDataFieldConstructionError;
use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionError;
use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
use crate::function::multiplexer_access_point_access_service_data_unit_generation_function::MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError;
use crate::function::multiplexer_access_point_multiplexing_function::MultiplexerAccessPointMultiplexingFunctionError;
use crate::function::multiplexer_access_point_octet_stream_processing_function::MultiplexerAccessPointOctetStreamProcessingFunctionError;
use crate::function::multiplexer_access_point_packet_processing_function::MultiplexerAccessPointPacketProcessingFunctionError;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
use crate::function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunctionError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendingEndError<ApplySecurityError = Infallible, ChannelCodingError = Infallible, UserError = Infallible> {
    UnmanagedServiceAccessPoint,
    ViolatedServiceRestriction,
    InvalidServiceDataUnitLength,
    MultiplexerAccessPointPacketProcessingFunctionError(MultiplexerAccessPointPacketProcessingFunctionError),
    MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError(MultiplexerAccessPointAccessServiceDataUnitGenerationFunctionError),
    MultiplexerAccessPointOctetStreamProcessingFunctionError(MultiplexerAccessPointOctetStreamProcessingFunctionError),
    MultiplexerAccessPointMultiplexingFunctionError(MultiplexerAccessPointMultiplexingFunctionError),
    VirtualChannelPacketProcessingFunctionError(VirtualChannelPacketProcessingFunctionError),
    TransferFrameDataFieldConstructionError(TransferFrameDataFieldConstructionError),
    VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError<ApplySecurityError>),
    VirtualChannelMultiplexingFunctionError(VirtualChannelMultiplexingFunctionError),
    MasterChannelGenerationFunctionError(MasterChannelGenerationFunctionError),
    MasterChannelMultiplexingFunctionError(MasterChannelMultiplexingFunctionError),
    AllFramesGenerationFunctionError(AllFramesGenerationFunctionError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    ChannelCodingError(ChannelCodingError),
    UserError(UserError),
}
