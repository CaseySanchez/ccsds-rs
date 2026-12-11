pub mod virtual_channel_reception_function;

use crate::function::TransferFrameDataFieldIndication;
use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::VirtualChannelAccessStatusFields;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelReceptionFunctionError<ProcessSecurityError> {
    InvalidTransferFrameLength,
    InvalidVirtualChannelIdentifier,
    InvalidTransferFrameSecondaryHeaderFlag,
    InvalidOperationalControlFieldFlag,
    InvalidSynchronizationFlag,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    ProcessSecurityError(ProcessSecurityError),
}

/// CCSDS 132.0-B-3 - 4.3.3.2 Virtual Channel Reception Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelReceptionDataUnit<'a> {
    TransferFrameDataField(TransferFrameDataFieldIndication<'a>),
    VirtualChannelAccessServiceDataUnit { virtual_channel_access_service_data_unit: &'a [u8], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields },
}

/// CCSDS 132.0-B-3 - 4.3.3 Virtual Channel Reception Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelReceptionOutput<'a> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub data_unit: VirtualChannelReceptionDataUnit<'a>,
    pub frame_secondary_header_service_data_unit: Option<&'a [u8]>,
    pub operational_control_field_service_data_unit: Option<&'a [u8]>,
    pub loss_flag: bool,
}
