pub mod packet_assembly_function;

use crate::protocol_data_unit::space_packet::SpacePacketError;
use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PacketSequenceControlError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketAssemblyFunctionError {
    InvalidApplicationProcessIdentifier,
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
