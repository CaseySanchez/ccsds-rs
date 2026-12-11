pub mod virtual_channel_reception_function;

use core::convert::Infallible;

use crate::function::managed_parameters::ManagedParametersError;
use crate::protocol_data_unit::communications_link_control_word::CommunicationsLinkControlWordError;
use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelReceptionFunctionError<ProcessSecurityError = Infallible> {
    ManagedParametersError(ManagedParametersError),
    UnmanagedVirtualChannel,
    UnmanagedMultiplexerAccessPointChannel,
    InvalidFrameAcceptanceAndReportingMechanism,
    TcTransferFrameError(TcTransferFrameError),
    TransferFrameDataFieldError(TransferFrameDataFieldError),
    CommunicationsLinkControlWordError(CommunicationsLinkControlWordError),
    ProcessSecurityError(ProcessSecurityError),
}

/// CCSDS 232.0-B-4 - 4.4.6 Frame Delivery Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceAccessPoint {
    MultiplexerAccessPointDemultiplexingFunction,
    VirtualChannelPacketExtractionFunction,
    VirtualChannelAccessServiceUser,
}
