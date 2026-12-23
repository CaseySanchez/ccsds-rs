use core::unreachable;

use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use crate::protocol_data_unit::encapsulation_packet::packet_header::PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET;

pub use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
pub use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;

/// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
pub struct PacketHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> PacketHeader<'a> {
    /// CCSDS 133.1-B-3 - 4.1.2.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, PacketHeaderError> {
        if !matches!(buffer.len(), 1 | 2 | 4 | 8) {
            return Err(PacketHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.1-B-3 - 4.1.2.1 General
    pub fn validate(&self) -> Result<(), PacketHeaderError> {
        let length_of_length = self.length_of_length();

        if self.buffer.len() != length_of_length.packet_header_length() {
            return Err(PacketHeaderError::InvalidLength);
        }

        if self.packet_version_number() != PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET {
            return Err(PacketHeaderError::InvalidPacketVersionNumber);
        }

        let encapsulation_protocol_identifier = self.encapsulation_protocol_identifier();

        if length_of_length == LengthOfLength::Absent && encapsulation_protocol_identifier != ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE {
            return Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifier);
        }

        if encapsulation_protocol_identifier == ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED && !length_of_length.user_defined_field_present() {
            return Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifier);
        }

        if let Some(encapsulation_protocol_identifier_extension) = self.encapsulation_protocol_identifier_extension()
            && encapsulation_protocol_identifier != ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED
            && encapsulation_protocol_identifier_extension != 0
        {
            return Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifierExtension);
        }

        Ok(())
    }

    /// CCSDS 133.1-B-3 - 4.1.2.2 Packet Version Number
    pub fn packet_version_number(&self) -> u8 {
        let mut packet_version_number = 0u8;

        packet_version_number |= (self.buffer[0] & 0b11100000) >> 5;

        packet_version_number
    }

    /// CCSDS 133.1-B-3 - 4.1.2.3 Encapsulation Protocol ID
    pub fn encapsulation_protocol_identifier(&self) -> u8 {
        let mut encapsulation_protocol_identifier = 0u8;

        encapsulation_protocol_identifier |= (self.buffer[0] & 0b00011100) >> 2;

        encapsulation_protocol_identifier
    }

    /// CCSDS 133.1-B-3 - 4.1.2.4 Length of Length
    pub fn length_of_length(&self) -> LengthOfLength {
        let mut length_of_length = 0u8;

        length_of_length |= self.buffer[0] & 0b00000011;

        match LengthOfLength::try_from(length_of_length) {
            Ok(length_of_length) => length_of_length,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.1-B-3 - 4.1.2.5 User Defined Field
    pub fn user_defined_field(&self) -> Option<u8> {
        if !self.length_of_length().user_defined_field_present() {
            return None;
        }

        let octet = match self.buffer.get(1) {
            Some(octet) => *octet,
            None => return None,
        };

        let mut user_defined_field = 0u8;

        user_defined_field |= (octet & 0b11110000) >> 4;

        Some(user_defined_field)
    }

    /// CCSDS 133.1-B-3 - 4.1.2.6 Encapsulation Protocol ID Extension
    pub fn encapsulation_protocol_identifier_extension(&self) -> Option<u8> {
        if !self.length_of_length().user_defined_field_present() {
            return None;
        }

        let octet = match self.buffer.get(1) {
            Some(octet) => *octet,
            None => return None,
        };

        let mut encapsulation_protocol_identifier_extension = 0u8;

        encapsulation_protocol_identifier_extension |= octet & 0b00001111;

        Some(encapsulation_protocol_identifier_extension)
    }

    /// CCSDS 133.1-B-3 - 4.1.2.7 CCSDS Defined Field
    pub fn ccsds_defined_field(&self) -> Option<u16> {
        if !self.length_of_length().ccsds_defined_field_present() {
            return None;
        }

        let ccsds_defined_field_start = 2usize;
        let ccsds_defined_field_end = ccsds_defined_field_start + 2;

        let octets = match self.buffer.get(ccsds_defined_field_start..ccsds_defined_field_end) {
            Some(octets) => octets,
            None => return None,
        };

        let mut ccsds_defined_field = 0u16;

        ccsds_defined_field |= (octets[0] as u16) << 8;
        ccsds_defined_field |= octets[1] as u16;

        Some(ccsds_defined_field)
    }

    /// CCSDS 133.1-B-3 - 4.1.2.8 Packet Length
    pub fn packet_length(&self) -> Option<u32> {
        let length_of_length = self.length_of_length();

        if length_of_length == LengthOfLength::Absent {
            return None;
        }

        let packet_length_end = length_of_length.packet_header_length();
        let packet_length_start = packet_length_end - length_of_length.packet_length_field_length();

        let octets = match self.buffer.get(packet_length_start..packet_length_end) {
            Some(octets) => octets,
            None => return None,
        };

        let mut packet_length = 0u32;

        for octet in octets {
            packet_length <<= 8;
            packet_length |= *octet as u32;
        }

        Some(packet_length)
    }

    /// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header::LengthOfLength;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header::PacketHeader;

    fn packet_header(buffer: &[u8]) -> PacketHeader<'_> {
        match PacketHeader::new(buffer) {
            Ok(packet_header) => packet_header,
            Err(packet_header_error) => panic!("invalid packet header: {:?}", packet_header_error),
        }
    }

    #[test]
    fn reads_one_octet_packet_header() {
        let packet_header = packet_header(&[0b1110_0000]);

        assert_eq!(packet_header.packet_version_number(), 0b111);
        assert_eq!(packet_header.encapsulation_protocol_identifier(), 0b000);
        assert_eq!(packet_header.length_of_length(), LengthOfLength::Absent);
        assert_eq!(packet_header.user_defined_field(), None);
        assert_eq!(packet_header.packet_length(), None);
    }

    #[test]
    fn reads_two_octet_packet_header() {
        let packet_header = packet_header(&[0b1110_1001, 0x2A]);

        assert_eq!(packet_header.encapsulation_protocol_identifier(), 0b010);
        assert_eq!(packet_header.length_of_length(), LengthOfLength::OneOctet);
        assert_eq!(packet_header.encapsulation_protocol_identifier_extension(), None);
        assert_eq!(packet_header.packet_length(), Some(0x2A));
    }

    #[test]
    fn reads_four_octet_packet_header() {
        let packet_header = packet_header(&[0b1111_1010, 0b1010_0101, 0x01, 0x02]);

        assert_eq!(packet_header.encapsulation_protocol_identifier(), 0b110);
        assert_eq!(packet_header.user_defined_field(), Some(0b1010));
        assert_eq!(packet_header.encapsulation_protocol_identifier_extension(), Some(0b0101));
        assert_eq!(packet_header.ccsds_defined_field(), None);
        assert_eq!(packet_header.packet_length(), Some(0x0102));
    }

    #[test]
    fn reads_eight_octet_packet_header() {
        let packet_header = packet_header(&[0b1110_0111, 0b0011_0000, 0xAB, 0xCD, 0x01, 0x02, 0x03, 0x04]);

        assert_eq!(packet_header.encapsulation_protocol_identifier(), 0b001);
        assert_eq!(packet_header.user_defined_field(), Some(0b0011));
        assert_eq!(packet_header.ccsds_defined_field(), Some(0xABCD));
        assert_eq!(packet_header.packet_length(), Some(0x01020304));
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(PacketHeader::new(&[]).err(), Some(PacketHeaderError::InvalidLength));
        assert_eq!(PacketHeader::new(&[0u8; 3]).err(), Some(PacketHeaderError::InvalidLength));
    }

    #[test]
    fn validates_fields() {
        assert_eq!(packet_header(&[0b1110_0000]).validate(), Ok(()));
        assert_eq!(packet_header(&[0b1111_1010, 0b1010_0101, 0x01, 0x02]).validate(), Ok(()));
        assert_eq!(packet_header(&[0b1110_0001]).validate(), Err(PacketHeaderError::InvalidLength));
        assert_eq!(packet_header(&[0b0000_0000]).validate(), Err(PacketHeaderError::InvalidPacketVersionNumber));
        assert_eq!(packet_header(&[0b1110_0100]).validate(), Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifier));
        assert_eq!(packet_header(&[0b1111_1001, 0x02]).validate(), Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifier));
        assert_eq!(packet_header(&[0b1110_0110, 0b0000_0001, 0x00, 0x04]).validate(), Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifierExtension));
    }

    #[test]
    fn omits_fields_beyond_buffer() {
        let packet_header = packet_header(&[0b1110_0011]);

        assert_eq!(packet_header.user_defined_field(), None);
        assert_eq!(packet_header.ccsds_defined_field(), None);
        assert_eq!(packet_header.packet_length(), None);
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 2];

        let octets = match PacketHeader::new(&buffer) {
            Ok(packet_header) => packet_header.buffer(),
            Err(packet_header_error) => panic!("invalid packet header: {:?}", packet_header_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_packet_header() {
        let buffer = [0b1110_1001, 0x04];

        let octets = packet_header(&buffer).into_buffer();

        assert_eq!(octets, &[0b1110_1001, 0x04]);
    }
}
