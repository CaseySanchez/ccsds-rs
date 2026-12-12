pub mod master_channel_demultiplexing_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::service::MasterChannelIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelDemultiplexingFunctionError {
    InvalidTransferFrameLength,
    InvalidMasterChannelIdentifier,
    ManagedParametersError(ManagedParametersError),
}

/// CCSDS 732.1-B-3 - 3.10 Master Channel Frame Service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelFrameServiceAccessPoint {
    pub master_channel_identifier: MasterChannelIdentifier,
    pub frame_loss_flag: bool,
}

impl MasterChannelFrameServiceAccessPoint {
    /// CCSDS 732.1-B-3 - 3.10 Master Channel Frame Service
    pub fn new(master_channel_identifier: MasterChannelIdentifier) -> Self {
        Self { master_channel_identifier, frame_loss_flag: false }
    }
}

/// CCSDS 732.1-B-3 - 4.3.10 Master Channel Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelDemultiplexingRoute {
    MasterChannelFrameService { master_channel_identifier: MasterChannelIdentifier, frame_loss_flag: bool },
    MasterChannelReception(MasterChannelIdentifier),
}
