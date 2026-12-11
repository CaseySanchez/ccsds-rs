pub mod master_channel_reception_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
use crate::service::MasterChannelIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterChannelReceptionFunctionError {
    InvalidTransferFrameLength,
    InvalidMasterChannelIdentifier,
    InvalidTransferFrameSecondaryHeader,
    InvalidOperationalControlField,
    ManagedParametersError(ManagedParametersError),
    TmTransferFrameError(TmTransferFrameError),
}

/// CCSDS 132.0-B-3 - 4.3.5 Master Channel Reception Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelReceptionOutput<'a> {
    pub master_channel_identifier: MasterChannelIdentifier,
    pub frame_secondary_header_service_data_unit: Option<&'a [u8]>,
    pub operational_control_field_service_data_unit: Option<&'a [u8]>,
    pub loss_flag: bool,
}
