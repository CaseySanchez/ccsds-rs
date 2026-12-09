pub mod virtual_channel_reception_function;

use core::convert::Infallible;

use crate::function::managed_parameters::ManagedParametersError;
use crate::function::virtual_channel_generation_function::SegmentHeaderParameters;
use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::TransferFrameDataFieldError;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelReceptionFunctionError<FrameAcceptanceAndReportingMechanismError = Infallible, ProcessSecurityError = Infallible> {
    ManagedParametersError(ManagedParametersError),
    UnmanagedVirtualChannel,
    TcTransferFrameError(TcTransferFrameError),
    TransferFrameDataFieldError(TransferFrameDataFieldError),
    FrameAcceptanceAndReportingMechanismError(FrameAcceptanceAndReportingMechanismError),
    ProcessSecurityError(ProcessSecurityError),
}

/// CCSDS 232.0-B-4 - 4.4.6 Frame Delivery Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameDataUnitIndication<'a> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub segment_header: Option<SegmentHeaderParameters>,
    pub user_data: &'a [u8],
    pub service_type: ServiceType,
}
