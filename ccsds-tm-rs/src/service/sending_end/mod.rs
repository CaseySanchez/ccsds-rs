pub mod sending_end;

use core::convert::Infallible;

use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
use crate::function::master_channel_generation_function::MasterChannelGenerationFunctionError;
use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
use crate::function::packet_processing_function::PacketProcessingFunctionError;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendingEndError<ApplySecurityError = Infallible, ChannelCodingError = Infallible> {
    UnmanagedServiceAccessPoint,
    InvalidTransferFrameLength,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    PacketProcessingFunctionError(PacketProcessingFunctionError),
    VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError<ApplySecurityError>),
    VirtualChannelMultiplexingFunctionError(VirtualChannelMultiplexingFunctionError),
    MasterChannelGenerationFunctionError(MasterChannelGenerationFunctionError),
    MasterChannelMultiplexingFunctionError(MasterChannelMultiplexingFunctionError),
    AllFramesGenerationFunctionError(AllFramesGenerationFunctionError),
    ChannelCodingError(ChannelCodingError),
}

/// CCSDS 132.0-B-3 - 4.2.7 All Frames Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelCodingRequest<'a> {
    pub transfer_frame: &'a [u8],
}
