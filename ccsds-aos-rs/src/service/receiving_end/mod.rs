pub mod receiving_end;

#[cfg(feature = "async")]
pub mod async_receiving_end;

use core::convert::Infallible;

use crate::function::bitstream_extraction_function::BitstreamExtractionFunctionError;
use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunctionError;
use crate::function::packet_extraction_function::PacketExtractionFunctionError;
use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunctionError;
use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
use crate::service::bitstream_service::bitstream_indication::BitstreamIndication;
use crate::service::insert_service::insert_indication::InsertIndication;
use crate::service::master_channel_frame_service::master_channel_frame_indication::MasterChannelFrameIndication;
use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_indication::VirtualChannelFrameIndication;
use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_indication::VirtualChannelOperationalControlFieldIndication;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivingEndError<ProcessSecurityError = Infallible> {
    UnmanagedServiceAccessPoint,
    InvalidReceivedLength,
    ViolatedServiceRestriction,
    TransferFramePrimaryHeaderError(TransferFramePrimaryHeaderError),
    MasterChannelDemultiplexingFunctionError(MasterChannelDemultiplexingFunctionError),
    VirtualChannelDemultiplexingFunctionError(VirtualChannelDemultiplexingFunctionError),
    VirtualChannelReceptionFunctionError(VirtualChannelReceptionFunctionError<ProcessSecurityError>),
    PacketExtractionFunctionError(PacketExtractionFunctionError),
    BitstreamExtractionFunctionError(BitstreamExtractionFunctionError),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncReceivingEndError<ProcessSecurityError = Infallible, LowerError = Infallible, UserError = Infallible> {
    ReceivingEndError(ReceivingEndError<ProcessSecurityError>),
    LowerError(LowerError),
    UserError(UserError),
}

/// CCSDS 732.0-B-5 - 3.1 Overview
pub enum Indication<'a> {
    VirtualChannelPacketIndication(VirtualChannelPacketIndication<&'a [u8]>),
    BitstreamIndication(BitstreamIndication<&'a [u8]>),
    VirtualChannelAccessIndication(VirtualChannelAccessIndication<&'a [u8]>),
    VirtualChannelOperationalControlFieldIndication(VirtualChannelOperationalControlFieldIndication<&'a [u8]>),
    VirtualChannelFrameIndication(VirtualChannelFrameIndication<&'a [u8]>),
    MasterChannelFrameIndication(MasterChannelFrameIndication<&'a [u8]>),
    InsertIndication(InsertIndication<'a, &'a [u8]>),
}
