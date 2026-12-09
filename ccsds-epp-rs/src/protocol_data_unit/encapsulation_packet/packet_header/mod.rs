pub mod packet_header;
pub mod packet_header_mut;

use core::unreachable;

/// CCSDS 133.1-B-3 - 4.1.2.2 Packet Version Number
pub const PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET: u8 = 0b111;

/// CCSDS 133.1-B-3 - 4.1.2.3 Encapsulation Protocol ID
pub const ENCAPSULATION_PROTOCOL_IDENTIFIER_MAXIMUM: u8 = 0b111;

/// CCSDS 133.1-B-3 - 4.1.2.3 Encapsulation Protocol ID
pub const ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE: u8 = 0b000;

/// CCSDS 133.1-B-3 - 4.1.2.3 Encapsulation Protocol ID
pub const ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED: u8 = 0b110;

/// CCSDS 133.1-B-3 - 4.1.2.5 User Defined Field
pub const USER_DEFINED_FIELD_MAXIMUM: u8 = 0b1111;

/// CCSDS 133.1-B-3 - 4.1.2.6 Encapsulation Protocol ID Extension
pub const ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_MAXIMUM: u8 = 0b1111;

/// CCSDS 133.1-B-3 - 4.1.2.1 General
pub const PACKET_HEADER_LENGTH_MAXIMUM: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketHeaderError {
    InvalidLength,
    InvalidPacketVersionNumber,
    InvalidEncapsulationProtocolIdentifier,
    InvalidUserDefinedField,
    InvalidEncapsulationProtocolIdentifierExtension,
    InvalidPacketLength,
}

pub const LENGTH_OF_LENGTH_ABSENT: u8 = 0b00;
pub const LENGTH_OF_LENGTH_ONE_OCTET: u8 = 0b01;
pub const LENGTH_OF_LENGTH_TWO_OCTETS: u8 = 0b10;
pub const LENGTH_OF_LENGTH_FOUR_OCTETS: u8 = 0b11;

/// CCSDS 133.1-B-3 - 4.1.2.4 Length of Length
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthOfLength {
    Absent,
    OneOctet,
    TwoOctets,
    FourOctets,
}

impl TryFrom<u8> for LengthOfLength {
    type Error = u8;

    /// CCSDS 133.1-B-3 - 4.1.2.4 Length of Length
    fn try_from(length_of_length: u8) -> Result<Self, Self::Error> {
        match length_of_length {
            LENGTH_OF_LENGTH_ABSENT => Ok(LengthOfLength::Absent),
            LENGTH_OF_LENGTH_ONE_OCTET => Ok(LengthOfLength::OneOctet),
            LENGTH_OF_LENGTH_TWO_OCTETS => Ok(LengthOfLength::TwoOctets),
            LENGTH_OF_LENGTH_FOUR_OCTETS => Ok(LengthOfLength::FourOctets),
            _ => Err(length_of_length),
        }
    }
}

impl From<LengthOfLength> for u8 {
    /// CCSDS 133.1-B-3 - 4.1.2.4 Length of Length
    fn from(length_of_length: LengthOfLength) -> u8 {
        match length_of_length {
            LengthOfLength::Absent => LENGTH_OF_LENGTH_ABSENT,
            LengthOfLength::OneOctet => LENGTH_OF_LENGTH_ONE_OCTET,
            LengthOfLength::TwoOctets => LENGTH_OF_LENGTH_TWO_OCTETS,
            LengthOfLength::FourOctets => LENGTH_OF_LENGTH_FOUR_OCTETS,
        }
    }
}

impl LengthOfLength {
    /// CCSDS 133.1-B-3 - 4.1.2.4 Length of Length
    pub fn packet_length_field_length(&self) -> usize {
        match self {
            LengthOfLength::Absent => 0,
            LengthOfLength::OneOctet => 1,
            LengthOfLength::TwoOctets => 2,
            LengthOfLength::FourOctets => 4,
        }
    }

    /// CCSDS 133.1-B-3 - 4.1.2.1 General
    pub fn packet_header_length(&self) -> usize {
        match self {
            LengthOfLength::Absent => 1,
            LengthOfLength::OneOctet => 2,
            LengthOfLength::TwoOctets => 4,
            LengthOfLength::FourOctets => 8,
        }
    }

    /// CCSDS 133.1-B-3 - 4.1.2.1 General
    pub fn user_defined_field_present(&self) -> bool {
        matches!(self, LengthOfLength::TwoOctets | LengthOfLength::FourOctets)
    }

    /// CCSDS 133.1-B-3 - 4.1.2.1 General
    pub fn ccsds_defined_field_present(&self) -> bool {
        matches!(self, LengthOfLength::FourOctets)
    }

    /// CCSDS 133.1-B-3 - 4.1.2.8 Packet Length
    pub fn packet_length_maximum(&self) -> u32 {
        match self {
            LengthOfLength::Absent => 1,
            LengthOfLength::OneOctet => 0xFF,
            LengthOfLength::TwoOctets => 0xFFFF,
            LengthOfLength::FourOctets => 0xFFFF_FFFF,
        }
    }

    /// CCSDS 133.1-B-3 - 4.1.2.4 Length of Length
    pub(crate) fn from_packet_header_octet(octet: u8) -> Self {
        match LengthOfLength::try_from(octet & 0b00000011) {
            Ok(length_of_length) => length_of_length,
            Err(_) => unreachable!(),
        }
    }
}

/// CCSDS 133.1-B-3 - 4.1.2.1 General
pub(crate) fn validate_packet_header(buffer: &[u8]) -> Result<LengthOfLength, PacketHeaderError> {
    let first_octet = match buffer.first() {
        Some(first_octet) => *first_octet,
        None => return Err(PacketHeaderError::InvalidLength),
    };

    let length_of_length = LengthOfLength::from_packet_header_octet(first_octet);

    if buffer.len() != length_of_length.packet_header_length() {
        return Err(PacketHeaderError::InvalidLength);
    }

    if (first_octet & 0b11100000) >> 5 != PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET {
        return Err(PacketHeaderError::InvalidPacketVersionNumber);
    }

    let encapsulation_protocol_identifier = (first_octet & 0b00011100) >> 2;

    if length_of_length == LengthOfLength::Absent && encapsulation_protocol_identifier != ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE {
        return Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifier);
    }

    if encapsulation_protocol_identifier == ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED && !length_of_length.user_defined_field_present() {
        return Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifier);
    }

    if length_of_length.user_defined_field_present() && encapsulation_protocol_identifier != ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED && buffer[1] & 0b00001111 != 0 {
        return Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifierExtension);
    }

    Ok(length_of_length)
}
