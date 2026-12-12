pub mod virtual_channel_reception_function;

use core::convert::Infallible;

use crate::function::TransferFrameDataFieldIndication;
use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelReceptionFunctionError<ProcessSecurityError = Infallible> {
    ManagedParametersError(ManagedParametersError),
    UnmanagedVirtualChannel,
    InvalidFrameAcceptanceAndReportingMechanism,
    InvalidTransferFrameLength,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    ProcessSecurityError(ProcessSecurityError),
}

/// CCSDS 732.1-B-3 - 4.3.7.3 Virtual Channel Reception Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceAccessPoint {
    MultiplexerAccessPointDemultiplexingFunction,
    VirtualChannelPacketExtractionFunction,
    VirtualChannelAccessServiceUser,
}

/// CCSDS 732.1-B-3 - 4.3.7 Virtual Channel Reception Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelReceptionOutput<'a> {
    pub service_access_point: ServiceAccessPoint,
    pub transfer_frame_data_field_indication: TransferFrameDataFieldIndication<'a>,
}
