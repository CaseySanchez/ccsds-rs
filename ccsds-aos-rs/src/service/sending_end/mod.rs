pub mod sending_end;

#[cfg(feature = "async")]
pub mod async_sending_end;

use core::convert::Infallible;

use crate::function::all_frames_generation_function::AllFramesGenerationFunctionError;
use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
use crate::function::packet_processing_function::PacketProcessingFunctionError;
use crate::function::virtual_channel_generation_function::VirtualChannelGenerationFunctionError;
use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service_data_unit::bitstream_data::BitstreamDataError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendingEndError<ApplySecurityError = Infallible> {
    UnmanagedServiceAccessPoint,
    ViolatedServiceRestriction,
    InvalidTransferFrameLength,
    InvalidGlobalVirtualChannelIdentifier,
    InvalidMasterChannelIdentifier,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    PacketProcessingFunctionError(PacketProcessingFunctionError),
    BitstreamDataError(BitstreamDataError),
    VirtualChannelGenerationFunctionError(VirtualChannelGenerationFunctionError<ApplySecurityError>),
    VirtualChannelMultiplexingFunctionError(VirtualChannelMultiplexingFunctionError),
    MasterChannelMultiplexingFunctionError(MasterChannelMultiplexingFunctionError),
    AllFramesGenerationFunctionError(AllFramesGenerationFunctionError),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncSendingEndError<ApplySecurityError = Infallible, LowerError = Infallible> {
    SendingEndError(SendingEndError<ApplySecurityError>),
    LowerError(LowerError),
}

/// CCSDS 732.0-B-5 - 4.2.7 All Frames Generation Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelCodingRequest<'a> {
    pub transfer_frame: &'a [u8],
}

impl AsRef<[u8]> for ChannelCodingRequest<'_> {
    fn as_ref(&self) -> &[u8] {
        self.transfer_frame
    }
}
