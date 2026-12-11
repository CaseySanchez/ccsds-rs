pub mod packet_processing_function;

use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;

/// CCSDS 732.0-B-5 - 4.2.2 Packet Processing Function
pub const SPACE_PACKET_IDLE_PACKET_MINIMUM_LENGTH: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketProcessingFunctionError {
    InvalidMultiplexingProtocolDataUnitLength,
    InvalidIdlePattern,
    InvalidPacketVersionNumber,
    InvalidPacketLength,
    PacketPrimaryHeaderError(PacketPrimaryHeaderError),
    PacketIdentificationError(PacketIdentificationError),
    PacketHeaderError(PacketHeaderError),
}
