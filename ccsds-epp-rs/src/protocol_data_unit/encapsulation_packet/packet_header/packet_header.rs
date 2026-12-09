use crate::protocol_data_unit::encapsulation_packet::packet_header::validate_packet_header;

pub use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
pub use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;

/// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
pub struct PacketHeader<'a> {
    pub buffer: &'a [u8],
}

impl<'a> PacketHeader<'a> {
    /// CCSDS 133.1-B-3 - 4.1.2.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, PacketHeaderError> {
        if let Err(packet_header_error) = validate_packet_header(buffer) {
            return Err(packet_header_error);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.1-B-3 - 4.1.2.2 Packet Version Number
    pub fn packet_version_number(&self) -> u8 {
        (self.buffer[0] & 0b11100000) >> 5
    }

    /// CCSDS 133.1-B-3 - 4.1.2.3 Encapsulation Protocol ID
    pub fn encapsulation_protocol_identifier(&self) -> u8 {
        (self.buffer[0] & 0b00011100) >> 2
    }

    /// CCSDS 133.1-B-3 - 4.1.2.4 Length of Length
    pub fn length_of_length(&self) -> LengthOfLength {
        LengthOfLength::from_packet_header_octet(self.buffer[0])
    }

    /// CCSDS 133.1-B-3 - 4.1.2.5 User Defined Field
    pub fn user_defined_field(&self) -> Option<u8> {
        if !self.length_of_length().user_defined_field_present() {
            return None;
        }

        Some((self.buffer[1] & 0b11110000) >> 4)
    }

    /// CCSDS 133.1-B-3 - 4.1.2.6 Encapsulation Protocol ID Extension
    pub fn encapsulation_protocol_identifier_extension(&self) -> Option<u8> {
        if !self.length_of_length().user_defined_field_present() {
            return None;
        }

        Some(self.buffer[1] & 0b00001111)
    }

    /// CCSDS 133.1-B-3 - 4.1.2.7 CCSDS Defined Field
    pub fn ccsds_defined_field(&self) -> Option<u16> {
        if !self.length_of_length().ccsds_defined_field_present() {
            return None;
        }

        Some(((self.buffer[2] as u16) << 8) | self.buffer[3] as u16)
    }

    /// CCSDS 133.1-B-3 - 4.1.2.8 Packet Length
    pub fn packet_length(&self) -> Option<u32> {
        let length_of_length = self.length_of_length();

        if length_of_length == LengthOfLength::Absent {
            return None;
        }

        let packet_length_end = length_of_length.packet_header_length();
        let packet_length_start = packet_length_end - length_of_length.packet_length_field_length();

        let mut packet_length = 0u32;

        for octet in &self.buffer[packet_length_start..packet_length_end] {
            packet_length = (packet_length << 8) | *octet as u32;
        }

        Some(packet_length)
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
    fn rejects_invalid_packet_header() {
        assert_eq!(PacketHeader::new(&[]).err(), Some(PacketHeaderError::InvalidLength));
        assert_eq!(PacketHeader::new(&[0b1110_0001]).err(), Some(PacketHeaderError::InvalidLength));
        assert_eq!(PacketHeader::new(&[0b0000_0000]).err(), Some(PacketHeaderError::InvalidPacketVersionNumber));
        assert_eq!(PacketHeader::new(&[0b1110_0100]).err(), Some(PacketHeaderError::InvalidEncapsulationProtocolIdentifier));
        assert_eq!(PacketHeader::new(&[0b1111_1001, 0x02]).err(), Some(PacketHeaderError::InvalidEncapsulationProtocolIdentifier));
        assert_eq!(PacketHeader::new(&[0b1110_0110, 0b0000_0001, 0x00, 0x04]).err(), Some(PacketHeaderError::InvalidEncapsulationProtocolIdentifierExtension));
    }
}
