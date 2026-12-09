pub mod packet_reception;

use core::convert::Infallible;

use crate::function::packet_extraction::PacketExtractionError;
use crate::protocol_data_unit::space_packet::SpacePacketError;
use crate::service::octet_string_service::octet_string_indication::OctetStringIndication;
use crate::service::packet_service::PacketServiceError;
use crate::service::packet_service::packet_indication::PacketIndication;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketReceptionError<ReceiverError = Infallible, UserError = Infallible> {
    UnmanagedApplicationProcessIdentifier(u16),
    InvalidReceivedLength,
    SpacePacketError(SpacePacketError),
    PacketServiceError(PacketServiceError),
    PacketExtractionError(PacketExtractionError),
    ReceiverError(ReceiverError),
    UserError(UserError),
}

/// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
pub(crate) enum PacketReceptionDelivery<'a> {
    PacketIndication(PacketIndication<'a>),
    OctetStringIndication(OctetStringIndication<'a>),
}
