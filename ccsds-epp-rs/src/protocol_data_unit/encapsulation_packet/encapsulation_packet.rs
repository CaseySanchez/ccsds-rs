pub use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::encapsulated_data_field::EncapsulatedDataField;
pub use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header::PacketHeader;

pub use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;

use core::unreachable;

use crate::protocol_data_unit::encapsulation_packet::ENCAPSULATION_PACKET_MAXIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::ENCAPSULATION_PACKET_MINIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::ENCAPSULATED_DATA_FIELD_MAXIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;

/// CCSDS 133.1-B-3 - 4.1 Encapsulation Packet
pub struct EncapsulationPacket<'a> {
    buffer: &'a [u8],
    packet_header_length: usize,
}

impl<'a> EncapsulationPacket<'a> {
    /// CCSDS 133.1-B-3 - 4.1.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, EncapsulationPacketError> {
        if !(ENCAPSULATION_PACKET_MINIMUM_LENGTH..=ENCAPSULATION_PACKET_MAXIMUM_LENGTH).contains(&(buffer.len() as u64)) {
            return Err(EncapsulationPacketError::InvalidLength);
        }

        let mut length_of_length = 0u8;

        length_of_length |= buffer[0] & 0b00000011;

        let length_of_length = match LengthOfLength::try_from(length_of_length) {
            Ok(length_of_length) => length_of_length,
            Err(_) => unreachable!(),
        };

        let packet_header_length = length_of_length.packet_header_length();

        match buffer.len().checked_sub(packet_header_length) {
            Some(encapsulated_data_field_length) if encapsulated_data_field_length as u64 <= ENCAPSULATED_DATA_FIELD_MAXIMUM_LENGTH => Ok(Self { buffer, packet_header_length }),
            _ => Err(EncapsulationPacketError::InvalidLength),
        }
    }

    /// CCSDS 133.1-B-3 - 4.1 Encapsulation Packet
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 133.1-B-3 - 4.1.1 General
    pub fn validate(&self) -> Result<(), EncapsulationPacketError> {
        let packet_header = self.packet_header();

        if let Err(packet_header_error) = packet_header.validate() {
            return Err(EncapsulationPacketError::PacketHeaderError(packet_header_error));
        }

        let packet_length = match packet_header.packet_length() {
            Some(packet_length) => u64::from(packet_length),
            None => self.packet_header_length as u64,
        };

        if packet_length != self.buffer.len() as u64 {
            return Err(EncapsulationPacketError::PacketLengthMismatch);
        }

        if self.encapsulated_data_field().is_none() && packet_header.encapsulation_protocol_identifier() != ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE {
            return Err(EncapsulationPacketError::AbsentEncapsulatedDataFieldNotIdle);
        }

        Ok(())
    }

    /// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
    pub fn packet_header(&self) -> PacketHeader<'a> {
        let packet_header_start = 0usize;
        let packet_header_end = packet_header_start + self.packet_header_length;

        match PacketHeader::new(&self.buffer[packet_header_start..packet_header_end]) {
            Ok(packet_header) => packet_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn encapsulated_data_field(&self) -> Option<EncapsulatedDataField<'a>> {
        let encapsulated_data_field_start = self.packet_header_length;
        let encapsulated_data_field_end = self.buffer.len();

        if encapsulated_data_field_start == encapsulated_data_field_end {
            return None;
        }

        match EncapsulatedDataField::new(&self.buffer[encapsulated_data_field_start..encapsulated_data_field_end]) {
            Ok(encapsulated_data_field) => Some(encapsulated_data_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
    pub fn into_packet_header(self) -> PacketHeader<'a> {
        let packet_header_start = 0usize;
        let packet_header_end = packet_header_start + self.packet_header_length;

        match PacketHeader::new(&self.buffer[packet_header_start..packet_header_end]) {
            Ok(packet_header) => packet_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn into_encapsulated_data_field(self) -> Option<EncapsulatedDataField<'a>> {
        let encapsulated_data_field_start = self.packet_header_length;
        let encapsulated_data_field_end = self.buffer.len();

        if encapsulated_data_field_start == encapsulated_data_field_end {
            return None;
        }

        match EncapsulatedDataField::new(&self.buffer[encapsulated_data_field_start..encapsulated_data_field_end]) {
            Ok(encapsulated_data_field) => Some(encapsulated_data_field),
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;
    use crate::protocol_data_unit::encapsulation_packet::encapsulation_packet::EncapsulationPacket;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;

    fn encapsulation_packet(buffer: &[u8]) -> EncapsulationPacket<'_> {
        match EncapsulationPacket::new(buffer) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(encapsulation_packet_error) => panic!("invalid encapsulation packet: {:?}", encapsulation_packet_error),
        }
    }

    #[test]
    fn accepts_one_octet_idle_packet() {
        let encapsulation_packet = encapsulation_packet(&[0b1110_0000]);

        assert_eq!(encapsulation_packet.packet_header().packet_length(), None);
        assert!(encapsulation_packet.encapsulated_data_field().is_none());
    }

    #[test]
    fn accepts_idle_packet_without_encapsulated_data_field() {
        let encapsulation_packet = encapsulation_packet(&[0b1110_0001, 0x02]);

        assert!(encapsulation_packet.encapsulated_data_field().is_none());
    }

    #[test]
    fn accepts_packet_with_encapsulated_data_field() {
        let buffer = [0b1110_1010, 0b0000_0000, 0x00, 0x06, 0xDE, 0xAD];
        let encapsulation_packet = encapsulation_packet(&buffer);

        match encapsulation_packet.encapsulated_data_field() {
            Some(encapsulated_data_field) => assert_eq!(encapsulated_data_field.buffer(), &[0xDE, 0xAD]),
            None => panic!("missing encapsulated data field"),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(EncapsulationPacket::new(&[]).err(), Some(EncapsulationPacketError::InvalidLength));
        assert_eq!(EncapsulationPacket::new(&[0b1110_0011, 0x00, 0x00]).err(), Some(EncapsulationPacketError::InvalidLength));
    }

    #[test]
    fn validates_fields() {
        assert_eq!(encapsulation_packet(&[0b1110_0000]).validate(), Ok(()));
        assert_eq!(encapsulation_packet(&[0b1110_1010, 0b0000_0000, 0x00, 0x06, 0xDE, 0xAD]).validate(), Ok(()));
        assert_eq!(encapsulation_packet(&[0b1110_0000, 0x00]).validate(), Err(EncapsulationPacketError::PacketLengthMismatch));
        assert_eq!(encapsulation_packet(&[0b1110_1001, 0x04, 0xDE]).validate(), Err(EncapsulationPacketError::PacketLengthMismatch));
        assert_eq!(encapsulation_packet(&[0b1110_1001, 0x02]).validate(), Err(EncapsulationPacketError::AbsentEncapsulatedDataFieldNotIdle));
        assert_eq!(encapsulation_packet(&[0b0000_0000]).validate(), Err(EncapsulationPacketError::PacketHeaderError(PacketHeaderError::InvalidPacketVersionNumber)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0b1110_1001, 0x04, 0xDE, 0xAD];

        let (octets, packet_header, encapsulated_data_field) = match EncapsulationPacket::new(&buffer) {
            Ok(encapsulation_packet) => (encapsulation_packet.buffer(), encapsulation_packet.packet_header(), encapsulation_packet.encapsulated_data_field()),
            Err(encapsulation_packet_error) => panic!("invalid encapsulation packet: {:?}", encapsulation_packet_error),
        };

        assert_eq!(octets, &buffer);
        assert_eq!(packet_header.buffer(), &[0b1110_1001, 0x04]);
        assert_eq!(encapsulated_data_field.map(|encapsulated_data_field| encapsulated_data_field.buffer()), Some([0xDE, 0xAD].as_slice()));
    }

    #[test]
    fn into_subfields_outlive_encapsulation_packet() {
        let buffer = [0b1110_1001, 0x04, 0xDE, 0xAD];
        let idle_buffer = [0b1110_0001, 0x02];

        let packet_header = encapsulation_packet(&buffer).into_packet_header();
        let encapsulated_data_field = encapsulation_packet(&buffer).into_encapsulated_data_field();
        let absent_encapsulated_data_field = encapsulation_packet(&idle_buffer).into_encapsulated_data_field();

        assert_eq!(packet_header.buffer(), &[0b1110_1001, 0x04]);
        assert_eq!(encapsulated_data_field.map(|encapsulated_data_field| encapsulated_data_field.buffer()), Some([0xDE, 0xAD].as_slice()));
        assert!(absent_encapsulated_data_field.is_none());
    }
}
