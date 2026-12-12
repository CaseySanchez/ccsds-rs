pub mod receiving_end;

use core::convert::Infallible;

use ccsds_io_rs::sender::Sender;

use crate::function::TransferFrameDataFieldExtractionError;
use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunctionError;
use crate::function::master_channel_reception_function::MasterChannelReceptionFunctionError;
use crate::function::multiplexer_access_point_access_service_data_unit_extraction_function::MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError;
use crate::function::multiplexer_access_point_demultiplexing_function::MultiplexerAccessPointDemultiplexingFunctionError;
use crate::function::multiplexer_access_point_octet_stream_extraction_function::MultiplexerAccessPointOctetStreamExtractionFunctionError;
use crate::function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunctionError;
use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunctionError;
use crate::function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunctionError;
use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
use crate::protocol_data_unit::uslp_transfer_frame::UslpTransferFrameError;
use crate::service::insert_service::insert_indication::InsertIndication;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_indication::MasterChannelOperationalControlFieldIndication;
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_indication::MultiplexerAccessPointAccessIndication;
use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_indication::OctetStreamIndication;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_indication::MultiplexerAccessPointPacketIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
use crate::service_data_unit::insert_service_data_unit::InsertServiceDataUnitError;
use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivingEndError<ProcessSecurityError = Infallible, UserError = Infallible, ReceiverError = Infallible> {
    UnmanagedServiceAccessPoint,
    InvalidReceivedLength,
    ViolatedServiceRestriction,
    UslpTransferFrameError(UslpTransferFrameError),
    MasterChannelDemultiplexingFunctionError(MasterChannelDemultiplexingFunctionError),
    MasterChannelReceptionFunctionError(MasterChannelReceptionFunctionError),
    VirtualChannelDemultiplexingFunctionError(VirtualChannelDemultiplexingFunctionError),
    VirtualChannelReceptionFunctionError(VirtualChannelReceptionFunctionError<ProcessSecurityError>),
    VirtualChannelPacketExtractionFunctionError(VirtualChannelPacketExtractionFunctionError),
    MultiplexerAccessPointDemultiplexingFunctionError(MultiplexerAccessPointDemultiplexingFunctionError),
    MultiplexerAccessPointPacketExtractionFunctionError(MultiplexerAccessPointPacketExtractionFunctionError),
    MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError(MultiplexerAccessPointAccessServiceDataUnitExtractionFunctionError),
    MultiplexerAccessPointOctetStreamExtractionFunctionError(MultiplexerAccessPointOctetStreamExtractionFunctionError),
    TransferFrameDataFieldExtractionError(TransferFrameDataFieldExtractionError),
    OperationalControlFieldServiceDataUnitError(OperationalControlFieldServiceDataUnitError),
    InsertServiceDataUnitError(InsertServiceDataUnitError),
    ReceiverError(ReceiverError),
    UserError(UserError),
}

/// CCSDS 732.1-B-3 - 3.1 Overview
pub trait ServiceUser<UserError>:
    for<'x> Sender<MultiplexerAccessPointPacketIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelPacketIndication<'x>, Error = UserError>
    + for<'x> Sender<MultiplexerAccessPointAccessIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelAccessIndication<'x>, Error = UserError>
    + for<'x> Sender<OctetStreamIndication<'x>, Error = UserError>
    + for<'x> Sender<MasterChannelOperationalControlFieldIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelFrameIndication<'x>, Error = UserError>
    + for<'x> Sender<MasterChannelFrameIndication<'x>, Error = UserError>
    + for<'x> Sender<InsertIndication<'x>, Error = UserError>
{
}

impl<User, UserError> ServiceUser<UserError> for User where
    User: for<'x> Sender<MultiplexerAccessPointPacketIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelPacketIndication<'x>, Error = UserError>
        + for<'x> Sender<MultiplexerAccessPointAccessIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelAccessIndication<'x>, Error = UserError>
        + for<'x> Sender<OctetStreamIndication<'x>, Error = UserError>
        + for<'x> Sender<MasterChannelOperationalControlFieldIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelFrameIndication<'x>, Error = UserError>
        + for<'x> Sender<MasterChannelFrameIndication<'x>, Error = UserError>
        + for<'x> Sender<InsertIndication<'x>, Error = UserError>
{
}
