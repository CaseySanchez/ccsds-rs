pub mod sending_end;

use core::convert::Infallible;

use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
use crate::function::bitstream_processing_function::BitstreamProcessingFunctionError;
use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
use crate::function::packet_processing_function::PacketProcessingFunctionError;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendingEndError<ApplySecurityError = Infallible, ChannelCodingError = Infallible> {
    UnmanagedServiceAccessPoint,
    ViolatedServiceRestriction,
    InvalidTransferFrameLength,
    InvalidGlobalVirtualChannelIdentifier,
    InvalidMasterChannelIdentifier,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    PacketProcessingFunctionError(PacketProcessingFunctionError),
    BitstreamProcessingFunctionError(BitstreamProcessingFunctionError),
    VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError<ApplySecurityError>),
    VirtualChannelMultiplexingFunctionError(VirtualChannelMultiplexingFunctionError),
    MasterChannelMultiplexingFunctionError(MasterChannelMultiplexingFunctionError),
    AllFramesGenerationFunctionError(AllFramesGenerationFunctionError),
    ChannelCodingError(ChannelCodingError),
}

/// CCSDS 732.0-B-5 - 4.2.7 All Frames Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelCodingRequest<'a> {
    pub transfer_frame: &'a [u8],
}
