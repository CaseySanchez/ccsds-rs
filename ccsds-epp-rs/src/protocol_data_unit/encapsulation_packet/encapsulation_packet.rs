pub use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::encapsulated_data_field::EncapsulatedDataField;
pub use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header::PacketHeader;

pub use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;

use core::unreachable;

use crate::protocol_data_unit::encapsulation_packet::ENCAPSULATION_PACKET_MAXIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::ENCAPSULATION_PACKET_MINIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;

/// CCSDS 133.1-B-3 - 4.1 Encapsulation Packet
pub struct EncapsulationPacket<'a> {
    pub buffer: &'a [u8],
    pub packet_header: PacketHeader<'a>,
    pub encapsulated_data_field: Option<EncapsulatedDataField<'a>>,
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

        let (packet_header_buffer, encapsulated_data_field_buffer) = match buffer.split_at_checked(length_of_length.packet_header_length()) {
            Some(buffers) => buffers,
            None => return Err(EncapsulationPacketError::InvalidLength),
        };

        let packet_header = match PacketHeader::new(packet_header_buffer) {
            Ok(packet_header) => packet_header,
            Err(packet_header_error) => return Err(EncapsulationPacketError::PacketHeaderError(packet_header_error)),
        };

        let encapsulated_data_field = if encapsulated_data_field_buffer.is_empty() {
            None
        } else {
            match EncapsulatedDataField::new(encapsulated_data_field_buffer) {
                Ok(encapsulated_data_field) => Some(encapsulated_data_field),
                Err(encapsulated_data_field_error) => return Err(EncapsulationPacketError::EncapsulatedDataFieldError(encapsulated_data_field_error)),
            }
        };

        Ok(Self {
            buffer,
            packet_header,
            encapsulated_data_field,
        })
    }

    /// CCSDS 133.1-B-3 - 4.1.1 General
    pub fn validate(&self) -> Result<(), EncapsulationPacketError> {
        if let Err(packet_header_error) = self.packet_header.validate() {
            return Err(EncapsulationPacketError::PacketHeaderError(packet_header_error));
        }

        let encapsulation_packet_length = self.buffer.len();

        let packet_length = match self.packet_header.packet_length() {
            Some(packet_length) => packet_length as u64,
            None => self.packet_header.buffer.len() as u64,
        };

        if packet_length != encapsulation_packet_length as u64 {
            return Err(EncapsulationPacketError::PacketLengthMismatch);
        }

        if self.encapsulated_data_field.is_none() && self.packet_header.encapsulation_protocol_identifier() != ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE {
            return Err(EncapsulationPacketError::AbsentEncapsulatedDataFieldNotIdle);
        }

        Ok(())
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

        assert_eq!(encapsulation_packet.packet_header.packet_length(), None);
        assert!(encapsulation_packet.encapsulated_data_field.is_none());
    }

    #[test]
    fn accepts_idle_packet_without_encapsulated_data_field() {
        let encapsulation_packet = encapsulation_packet(&[0b1110_0001, 0x02]);

        assert!(encapsulation_packet.encapsulated_data_field.is_none());
    }

    #[test]
    fn accepts_packet_with_encapsulated_data_field() {
        let buffer = [0b1110_1010, 0b0000_0000, 0x00, 0x06, 0xDE, 0xAD];
        let encapsulation_packet = encapsulation_packet(&buffer);

        match encapsulation_packet.encapsulated_data_field {
            Some(encapsulated_data_field) => assert_eq!(encapsulated_data_field.buffer, &[0xDE, 0xAD]),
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
}
