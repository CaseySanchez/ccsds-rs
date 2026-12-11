pub mod master_channel_demultiplexing_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::MasterChannelIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelDemultiplexingFunctionError {
    InvalidTransferFrameLength,
    InvalidMasterChannelIdentifier,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
}

/// CCSDS 732.0-B-5 - 3.8 Master Channel Frame Service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelFrameServiceAccessPoint {
    pub master_channel_identifier: MasterChannelIdentifier,
    pub frame_loss_flag: bool,
}

impl MasterChannelFrameServiceAccessPoint {
    /// CCSDS 732.0-B-5 - 3.8 Master Channel Frame Service
    pub fn new(master_channel_identifier: MasterChannelIdentifier) -> Self {
        Self { master_channel_identifier, frame_loss_flag: false }
    }
}

/// CCSDS 732.0-B-5 - 4.3.6 Master Channel Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelDemultiplexingRoute {
    MasterChannelFrameService { master_channel_identifier: MasterChannelIdentifier, frame_loss_flag: bool },
    VirtualChannelDemultiplexing(MasterChannelIdentifier),
}
