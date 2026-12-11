pub mod master_channel_demultiplexing_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::MasterChannelIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelDemultiplexingFunctionError {
    InvalidTransferFrameLength,
    InvalidMasterChannelIdentifier,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
}

/// CCSDS 132.0-B-3 - 3.10 Master Channel Frame (MCF) Service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelFrameServiceAccessPoint {
    pub master_channel_identifier: MasterChannelIdentifier,
    pub master_channel_frame_count: Option<u8>,
}

impl MasterChannelFrameServiceAccessPoint {
    /// CCSDS 132.0-B-3 - 3.10 Master Channel Frame (MCF) Service
    pub fn new(master_channel_identifier: MasterChannelIdentifier) -> Self {
        Self { master_channel_identifier, master_channel_frame_count: None }
    }
}

/// CCSDS 132.0-B-3 - 4.3.6 Master Channel Demultiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelDemultiplexingRoute {
    MasterChannelFrameService { master_channel_identifier: MasterChannelIdentifier, frame_loss_flag: bool },
    MasterChannelReception(MasterChannelIdentifier),
}
