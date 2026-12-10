pub mod packet_identification;
pub mod packet_sequence_control;

pub mod packet_primary_header;
pub mod packet_primary_header_mut;

use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketIdentificationError;

pub const PACKET_PRIMARY_HEADER_LENGTH: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketPrimaryHeaderError {
    InvalidLength,
    InvalidPacketVersionNumber,
    PacketIdentificationError(PacketIdentificationError),
}

pub const PACKET_VERSION_NUMBER_VERSION_1: u8 = 0b000;

/// CCSDS 133.0-B-2 - 4.1.3.2 Packet Version Number
pub const PACKET_VERSION_NUMBER_MAXIMUM: u8 = 0b111;

/// CCSDS 133.0-B-2 - 4.1.3.2 Packet Version Number
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketVersionNumber {
    Version1,
    Reserved(u8),
}

impl From<u8> for PacketVersionNumber {
    /// CCSDS 133.0-B-2 - 4.1.3.2.2 Packet Version Number
    fn from(packet_version_number: u8) -> Self {
        match packet_version_number {
            PACKET_VERSION_NUMBER_VERSION_1 => PacketVersionNumber::Version1,
            reserved => PacketVersionNumber::Reserved(reserved),
        }
    }
}

impl From<PacketVersionNumber> for u8 {
    /// CCSDS 133.0-B-2 - 4.1.3.2.2 Packet Version Number
    fn from(packet_version_number: PacketVersionNumber) -> u8 {
        match packet_version_number {
            PacketVersionNumber::Version1 => PACKET_VERSION_NUMBER_VERSION_1,
            PacketVersionNumber::Reserved(reserved) => reserved,
        }
    }
}
