pub mod packet_request;
pub mod packet_indication;

use crate::protocol_data_unit::space_packet::SpacePacketError;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::APPLICATION_PROCESS_IDENTIFIER_MAXIMUM;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketServiceError {
    InvalidApplicationProcessIdentifier,
    SpacePacketError(SpacePacketError),
}

/// CCSDS 133.0-B-2 - 3.3.2.3 Packet Loss Indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketLossIndicator {
    NoPacketsLost,
    PacketsLost,
}

/// CCSDS 133.0-B-2 - 3.3.2.2 APID
pub(crate) fn validate_application_process_identifier(application_process_identifier: u16) -> Result<(), PacketServiceError> {
    if application_process_identifier > APPLICATION_PROCESS_IDENTIFIER_MAXIMUM {
        return Err(PacketServiceError::InvalidApplicationProcessIdentifier);
    }

    Ok(())
}
