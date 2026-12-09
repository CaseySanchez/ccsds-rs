pub mod packet_primary_header;
pub mod packet_data_field;

pub mod space_packet;
pub mod space_packet_mut;

pub use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;
pub use crate::protocol_data_unit::space_packet::packet_data_field::PacketDataFieldError;

use crate::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::space_packet::packet_primary_header::PacketVersionNumber;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_primary_header::PacketPrimaryHeader;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::APPLICATION_PROCESS_IDENTIFIER_IDLE;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;
use crate::protocol_data_unit::space_packet::packet_data_field::PACKET_DATA_FIELD_MINIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::packet_data_field::PACKET_DATA_FIELD_MAXIMUM_LENGTH;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpacePacketError {
    InvalidLength,
    InvalidPacketVersionNumber,
    PacketDataLengthMismatch,
    IdlePacketSecondaryHeader,
    PacketPrimaryHeaderError(PacketPrimaryHeaderError),
    PacketDataFieldError(PacketDataFieldError),
}

pub const SPACE_PACKET_MINIMUM_LENGTH: usize = PACKET_PRIMARY_HEADER_LENGTH + PACKET_DATA_FIELD_MINIMUM_LENGTH;
pub const SPACE_PACKET_MAXIMUM_LENGTH: usize = PACKET_PRIMARY_HEADER_LENGTH + PACKET_DATA_FIELD_MAXIMUM_LENGTH;

/// CCSDS 133.0-B-2 - 4.1.2 Space Packet Requirements
pub(crate) fn validate_space_packet(buffer: &[u8]) -> Result<SecondaryHeaderFlag, SpacePacketError> {
    if buffer.len() < SPACE_PACKET_MINIMUM_LENGTH || buffer.len() > SPACE_PACKET_MAXIMUM_LENGTH {
        return Err(SpacePacketError::InvalidLength);
    }

    let packet_primary_header_start = 0usize;
    let packet_primary_header_end = packet_primary_header_start + PACKET_PRIMARY_HEADER_LENGTH;

    let packet_primary_header = match PacketPrimaryHeader::new(&buffer[packet_primary_header_start..packet_primary_header_end]) {
        Ok(packet_primary_header) => packet_primary_header,
        Err(packet_primary_header_error) => return Err(SpacePacketError::PacketPrimaryHeaderError(packet_primary_header_error)),
    };

    if packet_primary_header.packet_version_number() != PacketVersionNumber::Version1 {
        return Err(SpacePacketError::InvalidPacketVersionNumber);
    }

    let packet_data_field_start = packet_primary_header_end;
    let packet_data_field_end = buffer.len();
    let packet_data_field_length = packet_data_field_end - packet_data_field_start;

    if usize::from(packet_primary_header.packet_data_length()) + 1 != packet_data_field_length {
        return Err(SpacePacketError::PacketDataLengthMismatch);
    }

    let packet_identification = packet_primary_header.packet_identification();
    let secondary_header_flag = packet_identification.secondary_header_flag();

    if packet_identification.application_process_identifier() == APPLICATION_PROCESS_IDENTIFIER_IDLE && secondary_header_flag == SecondaryHeaderFlag::Present {
        return Err(SpacePacketError::IdlePacketSecondaryHeader);
    }

    Ok(secondary_header_flag)
}
