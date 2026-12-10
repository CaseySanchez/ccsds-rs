pub use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::encapsulated_data_field_mut::EncapsulatedDataFieldMut;
pub use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header_mut::PacketHeaderMut;

pub use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;

use core::unreachable;

use crate::protocol_data_unit::encapsulation_packet::ENCAPSULATION_PACKET_MAXIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::ENCAPSULATION_PACKET_MINIMUM_LENGTH;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;

/// CCSDS 133.1-B-3 - 4.1 Encapsulation Packet
pub struct EncapsulationPacketMut<'a> {
    pub packet_header: PacketHeaderMut<'a>,
    pub encapsulated_data_field: Option<EncapsulatedDataFieldMut<'a>>,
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

        let (packet_header_buffer, encapsulated_data_field_buffer) = match buffer.split_at_mut_checked(length_of_length.packet_header_length()) {
            Some(buffers) => buffers,
            None => return Err(EncapsulationPacketError::InvalidLength),
        };

        let packet_header = match PacketHeaderMut::new(packet_header_buffer) {
            Ok(packet_header) => packet_header,
            Err(packet_header_error) => return Err(EncapsulationPacketError::PacketHeaderError(packet_header_error)),
        };

        let encapsulated_data_field = if encapsulated_data_field_buffer.is_empty() {
            None
        } else {
            match EncapsulatedDataFieldMut::new(encapsulated_data_field_buffer) {
                Ok(encapsulated_data_field) => Some(encapsulated_data_field),
                Err(encapsulated_data_field_error) => return Err(EncapsulationPacketError::EncapsulatedDataFieldError(encapsulated_data_field_error)),
            }
        };

        Ok(Self {
            packet_header,
            encapsulated_data_field,
        })
    }

    /// CCSDS 133.1-B-3 - 4.1.1 General
    pub fn validate(&self) -> Result<(), EncapsulationPacketError> {
        if let Err(packet_header_error) = self.packet_header.validate() {
            return Err(EncapsulationPacketError::PacketHeaderError(packet_header_error));
        }

        let encapsulation_packet_length = match &self.encapsulated_data_field {
            Some(encapsulated_data_field) => self.packet_header.buffer.len() + encapsulated_data_field.buffer.len(),
            None => self.packet_header.buffer.len(),
        };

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
    use crate::protocol_data_unit::encapsulation_packet::encapsulation_packet_mut::EncapsulationPacketMut;

    #[test]
    fn writes_each_component_in_place() {
        let mut buffer = [0b1110_1001, 0x04, 0x00, 0x00];

        match EncapsulationPacketMut::new(&mut buffer) {
            Ok(mut encapsulation_packet) => {
                assert_eq!(encapsulation_packet.packet_header.set_encapsulation_protocol_identifier(0b111), Ok(()));
                assert_eq!(encapsulation_packet.validate(), Ok(()));

                match encapsulation_packet.encapsulated_data_field {
                    Some(encapsulated_data_field) => encapsulated_data_field.buffer.copy_from_slice(&[0xBE, 0xEF]),
                    None => panic!("missing encapsulated data field"),
                }
            },
            Err(encapsulation_packet_error) => panic!("invalid encapsulation packet: {:?}", encapsulation_packet_error),
        }

        assert_eq!(buffer, [0b1111_1101, 0x04, 0xBE, 0xEF]);
    }

    #[test]
    fn rejects_invalid_encapsulation_packet() {
        assert_eq!(EncapsulationPacketMut::new(&mut []).err(), Some(EncapsulationPacketError::InvalidLength));

        match EncapsulationPacketMut::new(&mut [0b1110_1001, 0x03]) {
            Ok(encapsulation_packet) => assert_eq!(encapsulation_packet.validate(), Err(EncapsulationPacketError::PacketLengthMismatch)),
            Err(encapsulation_packet_error) => panic!("invalid encapsulation packet: {:?}", encapsulation_packet_error),
        }
    }
}
