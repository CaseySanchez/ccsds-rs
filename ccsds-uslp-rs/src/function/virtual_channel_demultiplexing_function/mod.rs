pub mod virtual_channel_demultiplexing_function;

use crate::function::VirtualChannelFrameCounts;
use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::GlobalVirtualChannelIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelDemultiplexingFunctionError {
    InvalidTransferFrameLength,
    InvalidMasterChannelIdentifier,
    InvalidVirtualChannelIdentifier,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
}

/// CCSDS 732.1-B-3 - 3.9 Virtual Channel Frame Service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelFrameServiceAccessPoint {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub virtual_channel_frame_counts: VirtualChannelFrameCounts,
}

impl VirtualChannelFrameServiceAccessPoint {
    /// CCSDS 732.1-B-3 - 3.9 Virtual Channel Frame Service
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier) -> Self {
        Self { global_virtual_channel_identifier, virtual_channel_frame_counts: VirtualChannelFrameCounts::new() }
    }
}

/// CCSDS 732.1-B-3 - 4.3.8 Virtual Channel Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelDemultiplexingRoute {
    VirtualChannelFrameService { global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, frame_loss_flag: bool },
    VirtualChannelReception(GlobalVirtualChannelIdentifier),
}
