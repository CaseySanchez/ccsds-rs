pub mod master_channel_reception_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::GlobalVirtualChannelIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelReceptionFunctionError {
    InvalidTransferFrameLength,
    InvalidMasterChannelIdentifier,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
}

/// CCSDS 732.1-B-3 - 4.3.9 Master Channel Reception Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelReceptionOutput<'a> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub operational_control_field_service_data_unit: &'a [u8],
    pub operational_control_field_service_data_unit_loss_flag: bool,
}
