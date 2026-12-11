pub mod receiving_end;

use core::convert::Infallible;

use ccsds_io_rs::sender::Sender;

use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunctionError;
use crate::function::master_channel_reception_function::MasterChannelReceptionFunctionError;
use crate::function::packet_extraction_function::PacketExtractionFunctionError;
use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunctionError;
use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
use crate::protocol_data_unit::tm_transfer_frame::TmTransferFrameError;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::master_channel_frame_secondary_header_service::master_channel_frame_secondary_header_indication::MasterChannelFrameSecondaryHeaderIndication;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_indication::MasterChannelOperationalControlFieldIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_secondary_header_service::virtual_channel_frame_secondary_header_indication::VirtualChannelFrameSecondaryHeaderIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_indication::VirtualChannelOperationalControlFieldIndication;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
use crate::service_data_unit::frame_secondary_header_service_data_unit::FrameSecondaryHeaderServiceDataUnitError;
use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivingEndError<ProcessSecurityError = Infallible, UserError = Infallible, ReceiverError = Infallible> {
    UnmanagedServiceAccessPoint,
    InvalidReceivedLength,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    TmTransferFrameError(TmTransferFrameError),
    MasterChannelDemultiplexingFunctionError(MasterChannelDemultiplexingFunctionError),
    MasterChannelReceptionFunctionError(MasterChannelReceptionFunctionError),
    VirtualChannelDemultiplexingFunctionError(VirtualChannelDemultiplexingFunctionError),
    VirtualChannelReceptionFunctionError(VirtualChannelReceptionFunctionError<ProcessSecurityError>),
    PacketExtractionFunctionError(PacketExtractionFunctionError),
    FrameSecondaryHeaderServiceDataUnitError(FrameSecondaryHeaderServiceDataUnitError),
    OperationalControlFieldServiceDataUnitError(OperationalControlFieldServiceDataUnitError),
    ReceiverError(ReceiverError),
    UserError(UserError),
}

/// CCSDS 132.0-B-3 - 3.1 Overview
pub trait ServiceUser<UserError>:
    for<'x> Sender<VirtualChannelPacketIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelAccessIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelFrameSecondaryHeaderIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelOperationalControlFieldIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelFrameIndication<'x>, Error = UserError>
    + for<'x> Sender<MasterChannelFrameSecondaryHeaderIndication<'x>, Error = UserError>
    + for<'x> Sender<MasterChannelOperationalControlFieldIndication<'x>, Error = UserError>
    + for<'x> Sender<MasterChannelFrameIndication<'x>, Error = UserError>
{
}

impl<User, UserError> ServiceUser<UserError> for User where
    User: for<'x> Sender<VirtualChannelPacketIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelAccessIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelFrameSecondaryHeaderIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelOperationalControlFieldIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelFrameIndication<'x>, Error = UserError>
        + for<'x> Sender<MasterChannelFrameSecondaryHeaderIndication<'x>, Error = UserError>
        + for<'x> Sender<MasterChannelOperationalControlFieldIndication<'x>, Error = UserError>
        + for<'x> Sender<MasterChannelFrameIndication<'x>, Error = UserError>
{
}
