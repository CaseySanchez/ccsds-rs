pub mod virtual_channel_reception_function;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::GlobalVirtualChannelIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelReceptionFunctionError<ProcessSecurityError> {
    InvalidTransferFrameLength,
    InvalidVirtualChannelIdentifier,
    ManagedParametersError(ManagedParametersError),
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    ProcessSecurityError(ProcessSecurityError),
}

/// CCSDS 732.0-B-5 - 4.3.4.2 Virtual Channel Reception Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelReceptionDataUnit<'a> {
    MultiplexingProtocolDataUnit(&'a [u8]),
    BitstreamProtocolDataUnit(&'a [u8]),
    VirtualChannelAccessServiceDataUnit(&'a [u8]),
    IdleData,
}

/// CCSDS 732.0-B-5 - 4.3.4 Virtual Channel Reception Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelReceptionOutput<'a> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub data_unit: VirtualChannelReceptionDataUnit<'a>,
    pub operational_control_field_service_data_unit: Option<&'a [u8]>,
    pub loss_flag: bool,
}
