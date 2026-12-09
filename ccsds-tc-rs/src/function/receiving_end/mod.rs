pub mod receiving_end;

use core::convert::Infallible;

use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::multiplexer_access_point_packet_extraction_function::MultiplexerAccessPointPacketExtractionFunctionError;
use crate::function::multiplexer_access_point_reception_function::MultiplexerAccessPointReceptionFunctionError;
use crate::function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunctionError;
use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_indication::MultiplexerAccessPointAccessIndication;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_indication::MultiplexerAccessPointPacketIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivingEndError<FrameAcceptanceAndReportingMechanismError = Infallible, ProcessSecurityError = Infallible, UserError = Infallible, ReceiverError = Infallible> {
    InvalidReceivedLength,
    VirtualChannelReceptionFunctionError(VirtualChannelReceptionFunctionError<FrameAcceptanceAndReportingMechanismError, ProcessSecurityError>),
    MultiplexerAccessPointPacketExtractionFunctionError(MultiplexerAccessPointPacketExtractionFunctionError<UserError>),
    MultiplexerAccessPointReceptionFunctionError(MultiplexerAccessPointReceptionFunctionError<UserError>),
    VirtualChannelPacketExtractionFunctionError(VirtualChannelPacketExtractionFunctionError<UserError>),
    ReceiverError(ReceiverError),
    UserError(UserError),
}

/// CCSDS 232.0-B-4 - 3.1 Overview
pub trait SyncUser<UserError>:
    for<'x> SyncSender<MultiplexerAccessPointPacketIndication<'x>, Error = UserError>
    + for<'x> SyncSender<VirtualChannelPacketIndication<'x>, Error = UserError>
    + for<'x> SyncSender<MultiplexerAccessPointAccessIndication<'x>, Error = UserError>
    + for<'x> SyncSender<VirtualChannelAccessIndication<'x>, Error = UserError>
    + for<'x> SyncSender<VirtualChannelFrameIndication<'x>, Error = UserError>
    + for<'x> SyncSender<MasterChannelFrameIndication<'x>, Error = UserError>
{
}

impl<User, UserError> SyncUser<UserError> for User where
    User: for<'x> SyncSender<MultiplexerAccessPointPacketIndication<'x>, Error = UserError>
        + for<'x> SyncSender<VirtualChannelPacketIndication<'x>, Error = UserError>
        + for<'x> SyncSender<MultiplexerAccessPointAccessIndication<'x>, Error = UserError>
        + for<'x> SyncSender<VirtualChannelAccessIndication<'x>, Error = UserError>
        + for<'x> SyncSender<VirtualChannelFrameIndication<'x>, Error = UserError>
        + for<'x> SyncSender<MasterChannelFrameIndication<'x>, Error = UserError>
{
}

/// CCSDS 232.0-B-4 - 3.1 Overview
pub trait AsyncUser<UserError>:
    for<'x> AsyncSender<MultiplexerAccessPointPacketIndication<'x>, Error = UserError>
    + for<'x> AsyncSender<VirtualChannelPacketIndication<'x>, Error = UserError>
    + for<'x> AsyncSender<MultiplexerAccessPointAccessIndication<'x>, Error = UserError>
    + for<'x> AsyncSender<VirtualChannelAccessIndication<'x>, Error = UserError>
    + for<'x> AsyncSender<VirtualChannelFrameIndication<'x>, Error = UserError>
    + for<'x> AsyncSender<MasterChannelFrameIndication<'x>, Error = UserError>
{
}

impl<User, UserError> AsyncUser<UserError> for User where
    User: for<'x> AsyncSender<MultiplexerAccessPointPacketIndication<'x>, Error = UserError>
        + for<'x> AsyncSender<VirtualChannelPacketIndication<'x>, Error = UserError>
        + for<'x> AsyncSender<MultiplexerAccessPointAccessIndication<'x>, Error = UserError>
        + for<'x> AsyncSender<VirtualChannelAccessIndication<'x>, Error = UserError>
        + for<'x> AsyncSender<VirtualChannelFrameIndication<'x>, Error = UserError>
        + for<'x> AsyncSender<MasterChannelFrameIndication<'x>, Error = UserError>
{
}
