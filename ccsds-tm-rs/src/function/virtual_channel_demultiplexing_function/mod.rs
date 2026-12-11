pub mod virtual_channel_demultiplexing_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::GlobalVirtualChannelIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelDemultiplexingFunctionError {
    InvalidTransferFrameLength,
    InvalidMasterChannelIdentifier,
    InvalidVirtualChannelIdentifier,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
}

/// CCSDS 132.0-B-3 - 3.7 Virtual Channel Frame (VCF) Service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelFrameServiceAccessPoint {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub virtual_channel_frame_count: Option<u8>,
}

impl VirtualChannelFrameServiceAccessPoint {
    /// CCSDS 132.0-B-3 - 3.7 Virtual Channel Frame (VCF) Service
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier) -> Self {
        Self { global_virtual_channel_identifier, virtual_channel_frame_count: None }
    }
}

/// CCSDS 132.0-B-3 - 4.3.4 Virtual Channel Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelDemultiplexingRoute {
    VirtualChannelFrameService { global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, frame_loss_flag: bool },
    VirtualChannelReception(GlobalVirtualChannelIdentifier),
}
