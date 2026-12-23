use core::unreachable;

use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_MAXIMUM;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::encapsulation_packet::packet_header::PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET;
use crate::protocol_data_unit::encapsulation_packet::packet_header::USER_DEFINED_FIELD_MAXIMUM;

pub use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
pub use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;

/// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
pub struct PacketHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> PacketHeaderMut<'a> {
    /// CCSDS 133.1-B-3 - 4.1.2.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, PacketHeaderError> {
        if !matches!(buffer.len(), 1 | 2 | 4 | 8) {
            return Err(PacketHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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

    /// CCSDS 133.1-B-3 - 4.1.2.2 Packet Version Number
    pub fn set_packet_version_number(&mut self, packet_version_number: u8) -> Result<(), PacketHeaderError> {
        if packet_version_number != PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET {
            return Err(PacketHeaderError::InvalidPacketVersionNumber);
        }

        self.buffer[0] &= !0b11100000;
        self.buffer[0] |= (packet_version_number << 5) & 0b11100000;

        Ok(())
    }

    /// CCSDS 133.1-B-3 - 4.1.2.3 Encapsulation Protocol ID
    pub fn set_encapsulation_protocol_identifier(&mut self, encapsulation_protocol_identifier: u8) -> Result<(), PacketHeaderError> {
        if encapsulation_protocol_identifier > ENCAPSULATION_PROTOCOL_IDENTIFIER_MAXIMUM {
            return Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifier);
        }

        self.buffer[0] &= !0b00011100;
        self.buffer[0] |= (encapsulation_protocol_identifier << 2) & 0b00011100;

        Ok(())
    }

    /// CCSDS 133.1-B-3 - 4.1.2.4 Length of Length
    pub fn set_length_of_length(&mut self, length_of_length: LengthOfLength) -> Result<(), PacketHeaderError> {
        if length_of_length.packet_header_length() != self.buffer.len() {
            return Err(PacketHeaderError::InvalidLength);
        }

        let length_of_length = u8::from(length_of_length);

        self.buffer[0] &= !0b00000011;
        self.buffer[0] |= length_of_length & 0b00000011;

        Ok(())
    }

    /// CCSDS 133.1-B-3 - 4.1.2.5 User Defined Field
    pub fn set_user_defined_field(&mut self, user_defined_field: u8) -> Result<(), PacketHeaderError> {
        if !self.length_of_length().user_defined_field_present() {
            return Err(PacketHeaderError::InvalidLength);
        }

        if user_defined_field > USER_DEFINED_FIELD_MAXIMUM {
            return Err(PacketHeaderError::InvalidUserDefinedField);
        }

        self.buffer[1] &= !0b11110000;
        self.buffer[1] |= (user_defined_field << 4) & 0b11110000;

        Ok(())
    }

    /// CCSDS 133.1-B-3 - 4.1.2.6 Encapsulation Protocol ID Extension
    pub fn set_encapsulation_protocol_identifier_extension(&mut self, encapsulation_protocol_identifier_extension: u8) -> Result<(), PacketHeaderError> {
        if !self.length_of_length().user_defined_field_present() {
            return Err(PacketHeaderError::InvalidLength);
        }

        if encapsulation_protocol_identifier_extension > ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_MAXIMUM {
            return Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifierExtension);
        }

        self.buffer[1] &= !0b00001111;
        self.buffer[1] |= encapsulation_protocol_identifier_extension & 0b00001111;

        Ok(())
    }

    /// CCSDS 133.1-B-3 - 4.1.2.7 CCSDS Defined Field
    pub fn set_ccsds_defined_field(&mut self, ccsds_defined_field: u16) -> Result<(), PacketHeaderError> {
        if !self.length_of_length().ccsds_defined_field_present() {
            return Err(PacketHeaderError::InvalidLength);
        }

        self.buffer[2] = (ccsds_defined_field >> 8) as u8;
        self.buffer[3] = ccsds_defined_field as u8;

        Ok(())
    }

    /// CCSDS 133.1-B-3 - 4.1.2.8 Packet Length
    pub fn set_packet_length(&mut self, packet_length: u32) -> Result<(), PacketHeaderError> {
        let length_of_length = self.length_of_length();

        if length_of_length == LengthOfLength::Absent {
            return Err(PacketHeaderError::InvalidLength);
        }

        if packet_length > length_of_length.packet_length_maximum() {
            return Err(PacketHeaderError::InvalidPacketLength);
        }

        let packet_length_end = length_of_length.packet_header_length();
        let packet_length_start = packet_length_end - length_of_length.packet_length_field_length();

        let mut remaining_packet_length = packet_length;

        for octet in self.buffer[packet_length_start..packet_length_end].iter_mut().rev() {
            *octet = remaining_packet_length as u8;
            remaining_packet_length >>= 8;
        }

        Ok(())
    }

    /// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header_mut::LengthOfLength;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header_mut::PacketHeaderMut;

    #[test]
    fn writes_eight_octet_packet_header_in_place() {
        let mut buffer = [0u8; 8];

        match PacketHeaderMut::new(&mut buffer) {
            Ok(mut packet_header) => {
                assert_eq!(packet_header.set_packet_version_number(0b111), Ok(()));
                assert_eq!(packet_header.set_encapsulation_protocol_identifier(0b110), Ok(()));
                assert_eq!(packet_header.set_length_of_length(LengthOfLength::FourOctets), Ok(()));
                assert_eq!(packet_header.set_user_defined_field(0b1001), Ok(()));
                assert_eq!(packet_header.set_encapsulation_protocol_identifier_extension(0b0011), Ok(()));
                assert_eq!(packet_header.set_ccsds_defined_field(0), Ok(()));
                assert_eq!(packet_header.set_packet_length(0x0102_0304), Ok(()));
                assert_eq!(packet_header.packet_version_number(), 0b111);
                assert_eq!(packet_header.encapsulation_protocol_identifier(), 0b110);
                assert_eq!(packet_header.length_of_length(), LengthOfLength::FourOctets);
                assert_eq!(packet_header.user_defined_field(), Some(0b1001));
                assert_eq!(packet_header.encapsulation_protocol_identifier_extension(), Some(0b0011));
                assert_eq!(packet_header.ccsds_defined_field(), Some(0));
                assert_eq!(packet_header.packet_length(), Some(0x0102_0304));
                assert_eq!(packet_header.validate(), Ok(()));
            },
            Err(packet_header_error) => panic!("invalid packet header: {:?}", packet_header_error),
        }

        assert_eq!(buffer, [0b1111_1011, 0b1001_0011, 0x00, 0x00, 0x01, 0x02, 0x03, 0x04]);
    }

    #[test]
    fn rejects_fields_absent_from_short_packet_headers() {
        let mut buffer = [0u8; 2];

        match PacketHeaderMut::new(&mut buffer) {
            Ok(mut packet_header) => {
                assert_eq!(packet_header.set_length_of_length(LengthOfLength::OneOctet), Ok(()));
                assert_eq!(packet_header.set_length_of_length(LengthOfLength::TwoOctets), Err(PacketHeaderError::InvalidLength));
                assert_eq!(packet_header.set_user_defined_field(0), Err(PacketHeaderError::InvalidLength));
                assert_eq!(packet_header.set_encapsulation_protocol_identifier_extension(0), Err(PacketHeaderError::InvalidLength));
                assert_eq!(packet_header.set_ccsds_defined_field(0), Err(PacketHeaderError::InvalidLength));
                assert_eq!(packet_header.set_packet_length(0x100), Err(PacketHeaderError::InvalidPacketLength));
            },
            Err(packet_header_error) => panic!("invalid packet header: {:?}", packet_header_error),
        }
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 4];

        match PacketHeaderMut::new(&mut buffer) {
            Ok(mut packet_header) => {
                assert_eq!(packet_header.set_packet_version_number(0b000), Err(PacketHeaderError::InvalidPacketVersionNumber));
                assert_eq!(packet_header.set_encapsulation_protocol_identifier(0b1000), Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifier));
                assert_eq!(packet_header.set_length_of_length(LengthOfLength::TwoOctets), Ok(()));
                assert_eq!(packet_header.set_user_defined_field(0b10000), Err(PacketHeaderError::InvalidUserDefinedField));
                assert_eq!(packet_header.set_encapsulation_protocol_identifier_extension(0b10000), Err(PacketHeaderError::InvalidEncapsulationProtocolIdentifierExtension));
            },
            Err(packet_header_error) => panic!("invalid packet header: {:?}", packet_header_error),
        }

        assert_eq!(PacketHeaderMut::new(&mut [0u8; 3]).err(), Some(PacketHeaderError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 2];

        let mut packet_header = match PacketHeaderMut::new(&mut buffer) {
            Ok(packet_header) => packet_header,
            Err(packet_header_error) => panic!("invalid packet header: {:?}", packet_header_error),
        };

        assert_eq!(packet_header.buffer(), &[0u8; 2]);

        packet_header.buffer_mut().fill(0xFF);

        assert_eq!(packet_header.buffer(), &[0xFF; 2]);
        assert_eq!(buffer, [0xFF; 2]);
    }

    #[test]
    fn into_buffer_mut_outlives_packet_header_mut() {
        let mut buffer = [0u8; 2];

        let octets = match PacketHeaderMut::new(&mut buffer) {
            Ok(packet_header) => packet_header.into_buffer_mut(),
            Err(packet_header_error) => panic!("invalid packet header: {:?}", packet_header_error),
        };

        octets.copy_from_slice(&[0b1110_1001, 0x04]);

        assert_eq!(buffer, [0b1110_1001, 0x04]);
    }
}
