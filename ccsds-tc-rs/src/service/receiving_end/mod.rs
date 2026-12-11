pub mod receiving_end;

use core::convert::Infallible;

use ccsds_io_rs::sender::Sender;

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
pub enum ReceivingEndError<ProcessSecurityError = Infallible, UserError = Infallible, ReceiverError = Infallible> {
    UnmanagedServiceAccessPoint,
    InvalidReceivedLength,
    VirtualChannelReceptionFunctionError(VirtualChannelReceptionFunctionError<ProcessSecurityError>),
    MultiplexerAccessPointPacketExtractionFunctionError(MultiplexerAccessPointPacketExtractionFunctionError),
    MultiplexerAccessPointReceptionFunctionError(MultiplexerAccessPointReceptionFunctionError),
    VirtualChannelPacketExtractionFunctionError(VirtualChannelPacketExtractionFunctionError),
    ReceiverError(ReceiverError),
    UserError(UserError),
}

/// CCSDS 232.0-B-4 - 3.1 Overview
pub trait ServiceUser<UserError>:
    for<'x> Sender<MultiplexerAccessPointPacketIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelPacketIndication<'x>, Error = UserError>
    + for<'x> Sender<MultiplexerAccessPointAccessIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelAccessIndication<'x>, Error = UserError>
    + for<'x> Sender<VirtualChannelFrameIndication<'x>, Error = UserError>
    + for<'x> Sender<MasterChannelFrameIndication<'x>, Error = UserError>
{
}

impl<User, UserError> ServiceUser<UserError> for User where
    User: for<'x> Sender<MultiplexerAccessPointPacketIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelPacketIndication<'x>, Error = UserError>
        + for<'x> Sender<MultiplexerAccessPointAccessIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelAccessIndication<'x>, Error = UserError>
        + for<'x> Sender<VirtualChannelFrameIndication<'x>, Error = UserError>
        + for<'x> Sender<MasterChannelFrameIndication<'x>, Error = UserError>
{
}
