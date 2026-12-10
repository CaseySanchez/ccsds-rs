pub mod packet_header;
pub mod packet_header_mut;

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

}
