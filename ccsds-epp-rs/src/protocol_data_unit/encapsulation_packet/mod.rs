pub mod packet_header;
pub mod encapsulated_data_field;

pub mod encapsulation_packet;
pub mod encapsulation_packet_mut;

pub use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::EncapsulatedDataFieldError;
pub use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;

use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header::PacketHeader;

/// CCSDS 133.1-B-3 - 4.1.1 General
pub const ENCAPSULATION_PACKET_MINIMUM_LENGTH: u64 = 1;

/// CCSDS 133.1-B-3 - 4.1.1 General
pub const ENCAPSULATION_PACKET_MAXIMUM_LENGTH: u64 = 4_294_967_295;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncapsulationPacketError {
    InvalidLength,
    PacketLengthMismatch,
    AbsentEncapsulatedDataFieldNotIdle,
    PacketHeaderError(PacketHeaderError),
    EncapsulatedDataFieldError(EncapsulatedDataFieldError),
}

/// CCSDS 133.1-B-3 - 4.1.1 General
pub(crate) fn validate_encapsulation_packet(buffer: &[u8]) -> Result<LengthOfLength, EncapsulationPacketError> {
    if !(ENCAPSULATION_PACKET_MINIMUM_LENGTH..=ENCAPSULATION_PACKET_MAXIMUM_LENGTH).contains(&(buffer.len() as u64)) {
        return Err(EncapsulationPacketError::InvalidLength);
    }

    let length_of_length = LengthOfLength::from_packet_header_octet(buffer[0]);

    let packet_header_start = 0usize;
    let packet_header_end = packet_header_start + length_of_length.packet_header_length();

    if packet_header_end > buffer.len() {
        return Err(EncapsulationPacketError::InvalidLength);
    }

    let packet_header = match PacketHeader::new(&buffer[packet_header_start..packet_header_end]) {
        Ok(packet_header) => packet_header,
        Err(packet_header_error) => return Err(EncapsulationPacketError::PacketHeaderError(packet_header_error)),
    };

    let packet_length = match packet_header.packet_length() {
        Some(packet_length) => packet_length as u64,
        None => packet_header_end as u64,
    };

    if packet_length != buffer.len() as u64 {
        return Err(EncapsulationPacketError::PacketLengthMismatch);
    }

    if packet_header_end == buffer.len() && packet_header.encapsulation_protocol_identifier() != ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE {
        return Err(EncapsulationPacketError::AbsentEncapsulatedDataFieldNotIdle);
    }

    Ok(length_of_length)
}
