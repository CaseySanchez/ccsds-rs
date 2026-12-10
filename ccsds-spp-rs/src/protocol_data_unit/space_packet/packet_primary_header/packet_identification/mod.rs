pub mod packet_identification;
pub mod packet_identification_mut;

pub const PACKET_IDENTIFICATION_LENGTH: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketIdentificationError {
    InvalidLength,
    InvalidApplicationProcessIdentifier,
    IdlePacketSecondaryHeader,
}

/// CCSDS 133.0-B-2 - 4.1.3.3.4 Application Process Identifier
pub const APPLICATION_PROCESS_IDENTIFIER_MAXIMUM: u16 = 0b111_1111_1111;

/// CCSDS 133.0-B-2 - 4.1.3.3.4.4 Application Process Identifier for Idle Packets
pub const APPLICATION_PROCESS_IDENTIFIER_IDLE: u16 = 0b111_1111_1111;

pub const PACKET_TYPE_TELEMETRY: u8 = 0b0;
pub const PACKET_TYPE_TELECOMMAND: u8 = 0b1;

/// CCSDS 133.0-B-2 - 4.1.3.3.2 Packet Type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketType {
    Telemetry,
    Telecommand,
}

impl TryFrom<u8> for PacketType {
    type Error = u8;

    /// CCSDS 133.0-B-2 - 4.1.3.3.2.3 Packet Type
    fn try_from(packet_type: u8) -> Result<Self, Self::Error> {
        match packet_type {
            PACKET_TYPE_TELEMETRY => Ok(PacketType::Telemetry),
            PACKET_TYPE_TELECOMMAND => Ok(PacketType::Telecommand),
            _ => Err(packet_type),
        }
    }
}

impl From<PacketType> for u8 {
    /// CCSDS 133.0-B-2 - 4.1.3.3.2.3 Packet Type
    fn from(packet_type: PacketType) -> u8 {
        match packet_type {
            PacketType::Telemetry => PACKET_TYPE_TELEMETRY,
            PacketType::Telecommand => PACKET_TYPE_TELECOMMAND,
        }
    }
}

pub const SECONDARY_HEADER_FLAG_ABSENT: u8 = 0b0;
pub const SECONDARY_HEADER_FLAG_PRESENT: u8 = 0b1;

/// CCSDS 133.0-B-2 - 4.1.3.3.3 Secondary Header Flag
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecondaryHeaderFlag {
    Absent,
    Present,
}

impl TryFrom<u8> for SecondaryHeaderFlag {
    type Error = u8;

    /// CCSDS 133.0-B-2 - 4.1.3.3.3.2 Secondary Header Flag
    fn try_from(secondary_header_flag: u8) -> Result<Self, Self::Error> {
        match secondary_header_flag {
            SECONDARY_HEADER_FLAG_ABSENT => Ok(SecondaryHeaderFlag::Absent),
            SECONDARY_HEADER_FLAG_PRESENT => Ok(SecondaryHeaderFlag::Present),
            _ => Err(secondary_header_flag),
        }
    }
}

impl From<SecondaryHeaderFlag> for u8 {
    /// CCSDS 133.0-B-2 - 4.1.3.3.3.2 Secondary Header Flag
    fn from(secondary_header_flag: SecondaryHeaderFlag) -> u8 {
        match secondary_header_flag {
            SecondaryHeaderFlag::Absent => SECONDARY_HEADER_FLAG_ABSENT,
            SecondaryHeaderFlag::Present => SECONDARY_HEADER_FLAG_PRESENT,
        }
    }
}
