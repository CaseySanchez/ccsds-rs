pub mod packet_primary_header;
pub mod packet_data_field;

pub mod space_packet;
pub mod space_packet_mut;

#[cfg(feature = "async")]
pub mod space_packet_framing;

pub use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;

use crate::protocol_data_unit::space_packet::packet_data_field::PACKET_DATA_FIELD_MAXIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::packet_data_field::PACKET_DATA_FIELD_MINIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpacePacketError {
    InvalidLength,
    PacketDataLengthMismatch,
    PacketPrimaryHeaderError(PacketPrimaryHeaderError),
}

pub const SPACE_PACKET_MINIMUM_LENGTH: usize = PACKET_PRIMARY_HEADER_LENGTH + PACKET_DATA_FIELD_MINIMUM_LENGTH;
pub const SPACE_PACKET_MAXIMUM_LENGTH: usize = PACKET_PRIMARY_HEADER_LENGTH + PACKET_DATA_FIELD_MAXIMUM_LENGTH;
