pub mod packet_primary_header;
pub mod packet_data_field;

pub mod space_packet;
pub mod space_packet_mut;

pub use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;
pub use crate::protocol_data_unit::space_packet::packet_data_field::PacketDataFieldError;

use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::space_packet::packet_data_field::PACKET_DATA_FIELD_MINIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::packet_data_field::PACKET_DATA_FIELD_MAXIMUM_LENGTH;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpacePacketError {
    InvalidLength,
    PacketDataLengthMismatch,
    PacketPrimaryHeaderError(PacketPrimaryHeaderError),
    PacketDataFieldError(PacketDataFieldError),
}

pub const SPACE_PACKET_MINIMUM_LENGTH: usize = PACKET_PRIMARY_HEADER_LENGTH + PACKET_DATA_FIELD_MINIMUM_LENGTH;
pub const SPACE_PACKET_MAXIMUM_LENGTH: usize = PACKET_PRIMARY_HEADER_LENGTH + PACKET_DATA_FIELD_MAXIMUM_LENGTH;
