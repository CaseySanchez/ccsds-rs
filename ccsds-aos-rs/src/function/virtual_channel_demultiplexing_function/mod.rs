pub mod virtual_channel_demultiplexing_function;

use crate::function::VirtualChannelFrameCount;
use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::GlobalVirtualChannelIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelDemultiplexingFunctionError {
    InvalidTransferFrameLength,
    InvalidMasterChannelIdentifier,
    InvalidVirtualChannelIdentifier,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
}

/// CCSDS 732.0-B-5 - 3.7 Virtual Channel Frame Service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelFrameServiceAccessPoint {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub virtual_channel_frame_count: Option<VirtualChannelFrameCount>,
}

impl VirtualChannelFrameServiceAccessPoint {
    /// CCSDS 732.0-B-5 - 3.7 Virtual Channel Frame Service
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier) -> Self {
        Self { global_virtual_channel_identifier, virtual_channel_frame_count: None }
    }
}

/// CCSDS 732.0-B-5 - 4.3.5 Virtual Channel Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelDemultiplexingRoute {
    VirtualChannelFrameService { global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, frame_loss_flag: bool },
    VirtualChannelReception(GlobalVirtualChannelIdentifier),
}
