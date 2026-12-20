pub mod receiving_end;

#[cfg(feature = "async")]
pub mod async_receiving_end;

use core::convert::Infallible;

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
pub enum ReceivingEndError<ProcessSecurityError = Infallible> {
    UnmanagedServiceAccessPoint,
    VirtualChannelReceptionFunctionError(VirtualChannelReceptionFunctionError<ProcessSecurityError>),
    MultiplexerAccessPointPacketExtractionFunctionError(MultiplexerAccessPointPacketExtractionFunctionError),
    MultiplexerAccessPointReceptionFunctionError(MultiplexerAccessPointReceptionFunctionError),
    VirtualChannelPacketExtractionFunctionError(VirtualChannelPacketExtractionFunctionError),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncReceivingEndError<ProcessSecurityError = Infallible, LowerError = Infallible, UserError = Infallible> {
    ReceivingEndError(ReceivingEndError<ProcessSecurityError>),
    LowerError(LowerError),
    UserError(UserError),
}

/// CCSDS 232.0-B-4 - 3.1 Overview
pub enum Indication<'a> {
    MultiplexerAccessPointPacketIndication(MultiplexerAccessPointPacketIndication<&'a [u8]>),
    VirtualChannelPacketIndication(VirtualChannelPacketIndication<&'a [u8]>),
    MultiplexerAccessPointAccessIndication(MultiplexerAccessPointAccessIndication<&'a [u8]>),
    VirtualChannelAccessIndication(VirtualChannelAccessIndication<&'a [u8]>),
    VirtualChannelFrameIndication(VirtualChannelFrameIndication<&'a [u8]>),
    MasterChannelFrameIndication(MasterChannelFrameIndication<&'a [u8]>),
}
