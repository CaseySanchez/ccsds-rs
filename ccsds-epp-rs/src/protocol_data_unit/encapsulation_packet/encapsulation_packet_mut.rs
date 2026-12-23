pub use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::encapsulated_data_field::EncapsulatedDataField;
pub use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::encapsulated_data_field_mut::EncapsulatedDataFieldMut;
pub use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header::PacketHeader;
pub use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header_mut::PacketHeaderMut;

pub use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;

use core::unreachable;

use crate::protocol_data_unit::encapsulation_packet::ENCAPSULATION_PACKET_MAXIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::ENCAPSULATION_PACKET_MINIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::ENCAPSULATED_DATA_FIELD_MAXIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;

/// CCSDS 133.1-B-3 - 4.1 Encapsulation Packet
pub struct EncapsulationPacketMut<'a> {
    buffer: &'a mut [u8],
    packet_header_length: usize,
}

impl<'a> EncapsulationPacketMut<'a> {
    /// CCSDS 133.1-B-3 - 4.1.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, EncapsulationPacketError> {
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
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 133.1-B-3 - 4.1 Encapsulation Packet
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn packet_header(&self) -> PacketHeader<'_> {
        let packet_header_start = 0usize;
        let packet_header_end = packet_header_start + self.packet_header_length;

        match PacketHeader::new(&self.buffer[packet_header_start..packet_header_end]) {
            Ok(packet_header) => packet_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
    pub fn packet_header_mut(&mut self) -> PacketHeaderMut<'_> {
        let packet_header_start = 0usize;
        let packet_header_end = packet_header_start + self.packet_header_length;

        match PacketHeaderMut::new(&mut self.buffer[packet_header_start..packet_header_end]) {
            Ok(packet_header) => packet_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn encapsulated_data_field(&self) -> Option<EncapsulatedDataField<'_>> {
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

    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn encapsulated_data_field_mut(&mut self) -> Option<EncapsulatedDataFieldMut<'_>> {
        let encapsulated_data_field_start = self.packet_header_length;
        let encapsulated_data_field_end = self.buffer.len();

        if encapsulated_data_field_start == encapsulated_data_field_end {
            return None;
        }

        match EncapsulatedDataFieldMut::new(&mut self.buffer[encapsulated_data_field_start..encapsulated_data_field_end]) {
            Ok(encapsulated_data_field) => Some(encapsulated_data_field),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
    pub fn into_packet_header_mut(self) -> PacketHeaderMut<'a> {
        let packet_header_start = 0usize;
        let packet_header_end = packet_header_start + self.packet_header_length;

        let buffer = self.buffer;

        match PacketHeaderMut::new(&mut buffer[packet_header_start..packet_header_end]) {
            Ok(packet_header) => packet_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
    pub fn into_encapsulated_data_field_mut(self) -> Option<EncapsulatedDataFieldMut<'a>> {
        let encapsulated_data_field_start = self.packet_header_length;
        let buffer = self.buffer;

        let encapsulated_data_field_end = buffer.len();

        if encapsulated_data_field_start == encapsulated_data_field_end {
            return None;
        }

        match EncapsulatedDataFieldMut::new(&mut buffer[encapsulated_data_field_start..encapsulated_data_field_end]) {
            Ok(encapsulated_data_field) => Some(encapsulated_data_field),
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;
    use crate::protocol_data_unit::encapsulation_packet::encapsulation_packet_mut::EncapsulationPacketMut;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;

    fn encapsulation_packet(buffer: &mut [u8]) -> EncapsulationPacketMut<'_> {
        match EncapsulationPacketMut::new(buffer) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(encapsulation_packet_error) => panic!("invalid encapsulation packet: {:?}", encapsulation_packet_error),
        }
    }

    #[test]
    fn writes_each_component_in_place() {
        let mut buffer = [0b1110_1001, 0x04, 0x00, 0x00];
        let mut encapsulation_packet = encapsulation_packet(&mut buffer);

        assert_eq!(encapsulation_packet.packet_header_mut().set_encapsulation_protocol_identifier(0b111), Ok(()));

        match encapsulation_packet.encapsulated_data_field_mut() {
            Some(mut encapsulated_data_field) => encapsulated_data_field.buffer_mut().copy_from_slice(&[0xBE, 0xEF]),
            None => panic!("missing encapsulated data field"),
        }

        assert_eq!(encapsulation_packet.packet_header().encapsulation_protocol_identifier(), 0b111);

        match encapsulation_packet.encapsulated_data_field() {
            Some(encapsulated_data_field) => assert_eq!(encapsulated_data_field.buffer(), &[0xBE, 0xEF]),
            None => panic!("missing encapsulated data field"),
        }

        assert_eq!(encapsulation_packet.validate(), Ok(()));
        assert_eq!(buffer, [0b1111_1101, 0x04, 0xBE, 0xEF]);
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0b1110_1001, 0x03, 0x00];
        let mut encapsulation_packet = encapsulation_packet(&mut buffer);

        encapsulation_packet.buffer_mut()[2] = 0xAA;

        assert_eq!(encapsulation_packet.buffer(), &[0b1110_1001, 0x03, 0xAA]);
    }

    #[test]
    fn omits_absent_encapsulated_data_field() {
        let mut buffer = [0b1110_0001, 0x02];
        let mut encapsulation_packet = encapsulation_packet(&mut buffer);

        assert!(encapsulation_packet.encapsulated_data_field().is_none());
        assert!(encapsulation_packet.encapsulated_data_field_mut().is_none());
        assert_eq!(encapsulation_packet.validate(), Ok(()));
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(EncapsulationPacketMut::new(&mut []).err(), Some(EncapsulationPacketError::InvalidLength));
        assert_eq!(EncapsulationPacketMut::new(&mut [0b1110_0011, 0x00, 0x00]).err(), Some(EncapsulationPacketError::InvalidLength));
    }

    #[test]
    fn validates_fields() {
        assert_eq!(encapsulation_packet(&mut [0b1110_1001, 0x03]).validate(), Err(EncapsulationPacketError::PacketLengthMismatch));
        assert_eq!(encapsulation_packet(&mut [0b1110_1001, 0x02]).validate(), Err(EncapsulationPacketError::AbsentEncapsulatedDataFieldNotIdle));
        assert_eq!(encapsulation_packet(&mut [0b0000_0000]).validate(), Err(EncapsulationPacketError::PacketHeaderError(PacketHeaderError::InvalidPacketVersionNumber)));
    }

    #[test]
    fn retains_packet_header_length_after_length_of_length_is_overwritten() {
        let mut buffer = [0b1110_0001, 0x02];
        let mut encapsulation_packet = encapsulation_packet(&mut buffer);

        encapsulation_packet.buffer_mut()[0] = 0b1110_0011;

        assert_eq!(encapsulation_packet.packet_header().buffer().len(), 2);
        assert_eq!(encapsulation_packet.validate(), Err(EncapsulationPacketError::PacketHeaderError(PacketHeaderError::InvalidLength)));
    }

    #[test]
    fn into_subfields_outlive_encapsulation_packet_mut() {
        let mut buffer = [0b1110_1001, 0x04, 0x00, 0x00];

        let mut packet_header = encapsulation_packet(&mut buffer).into_packet_header_mut();

        assert_eq!(packet_header.set_encapsulation_protocol_identifier(0b111), Ok(()));

        match encapsulation_packet(&mut buffer).into_encapsulated_data_field_mut() {
            Some(mut encapsulated_data_field) => encapsulated_data_field.buffer_mut().copy_from_slice(&[0xBE, 0xEF]),
            None => panic!("missing encapsulated data field"),
        }

        assert_eq!(buffer, [0b1111_1101, 0x04, 0xBE, 0xEF]);

        let mut idle_buffer = [0b1110_0001, 0x02];

        assert!(encapsulation_packet(&mut idle_buffer).into_encapsulated_data_field_mut().is_none());
        assert_eq!(idle_buffer, [0b1110_0001, 0x02]);
    }
}
