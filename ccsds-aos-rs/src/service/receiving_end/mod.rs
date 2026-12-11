pub mod receiving_end;

use core::convert::Infallible;

use ccsds_io_rs::sender::Sender;

use crate::function::bitstream_extraction_function::BitstreamExtractionFunctionError;
use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunctionError;
use crate::function::packet_extraction_function::PacketExtractionFunctionError;
use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunctionError;
use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
use crate::protocol_data_unit::aos_transfer_frame::AosTransferFrameError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::bitstream_service::bitstream_indication::BitstreamIndication;
use crate::service::insert_service::insert_indication::InsertIndication;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_indication::VirtualChannelOperationalControlFieldIndication;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
use crate::service_data_unit::bitstream_data::BitstreamDataError;
use crate::service_data_unit::insert_service_data_unit::InsertServiceDataUnitError;
use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivingEndError<ProcessSecurityError = Infallible, UserError = Infallible, ReceiverError = Infallible> {
    UnmanagedServiceAccessPoint,
    InvalidReceivedLength,
    ViolatedServiceRestriction,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    AosTransferFrameError(AosTransferFrameError),
    MasterChannelDemultiplexingFunctionError(MasterChannelDemultiplexingFunctionError),
    VirtualChannelDemultiplexingFunctionError(VirtualChannelDemultiplexingFunctionError),
    VirtualChannelReceptionFunctionError(VirtualChannelReceptionFunctionError<ProcessSecurityError>),
    PacketExtractionFunctionError(PacketExtractionFunctionError),
    BitstreamExtractionFunctionError(BitstreamExtractionFunctionError),
    BitstreamDataError(BitstreamDataError),
    OperationalControlFieldServiceDataUnitError(OperationalControlFieldServiceDataUnitError),
    InsertServiceDataUnitError(InsertServiceDataUnitError),
    ReceiverError(ReceiverError),
    UserError(UserError),
}

/// CCSDS 732.0-B-5 - 3.1 Overview
pub trait ServiceUser<UserError>:
    for<'x> Sender<VirtualChannelPacketIndication<'x>, Error = UserError>
    + for<'x> Sender<BitstreamIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelAccessIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelOperationalControlFieldIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelFrameIndication<'x>, Error = UserError>
    + for<'x> Sender<MasterChannelFrameIndication<'x>, Error = UserError>
    + for<'x> Sender<InsertIndication<'x>, Error = UserError>
{
}

impl<User, UserError> ServiceUser<UserError> for User where
    User: for<'x> Sender<VirtualChannelPacketIndication<'x>, Error = UserError>
        + for<'x> Sender<BitstreamIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelAccessIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelOperationalControlFieldIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelFrameIndication<'x>, Error = UserError>
        + for<'x> Sender<MasterChannelFrameIndication<'x>, Error = UserError>
        + for<'x> Sender<InsertIndication<'x>, Error = UserError>
{
}
