pub mod packet_assembly;

use crate::protocol_data_unit::space_packet::SpacePacketError;
use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PacketSequenceControlError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketAssemblyError {
    InvalidMaximumPacketLength,
    InvalidPacketSequenceCount,
    IdlePacketSecondaryHeader,
    MissingPacketSequenceCountOrPacketName,
    TelemetryPacketName,
    InvalidOctetStringLength,
    PacketLengthExceedsMaximum,
    BufferTooSmall,
    PacketPrimaryHeaderError(PacketPrimaryHeaderError),
    PacketIdentificationError(PacketIdentificationError),
    PacketSequenceControlError(PacketSequenceControlError),
    SpacePacketError(SpacePacketError),
}
