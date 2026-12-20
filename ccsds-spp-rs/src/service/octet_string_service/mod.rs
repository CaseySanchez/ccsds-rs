pub mod octet_string_request;
pub mod octet_string_indication;

use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::APPLICATION_PROCESS_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;
use crate::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::PACKET_SEQUENCE_COUNT_OR_PACKET_NAME_MAXIMUM;
use crate::service_data_unit::octet_string::OctetStringError;
use crate::service_data_unit::octet_string::octet_string::OctetString;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OctetStringServiceError {
    InvalidApplicationProcessIdentifier,
    InvalidPacketSequenceCountOrPacketName,
    MissingPacketSequenceCountOrPacketName,
    OctetStringError(OctetStringError),
}

/// CCSDS 133.0-B-2 - 3.4.2.3 Secondary Header Indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecondaryHeaderIndicator {
    Absent,
    Present,
}

impl From<SecondaryHeaderIndicator> for SecondaryHeaderFlag {
    /// CCSDS 133.0-B-2 - 3.4.2.3 Secondary Header Indicator
    fn from(secondary_header_indicator: SecondaryHeaderIndicator) -> Self {
        match secondary_header_indicator {
            SecondaryHeaderIndicator::Absent => SecondaryHeaderFlag::Absent,
            SecondaryHeaderIndicator::Present => SecondaryHeaderFlag::Present,
        }
    }
}

impl From<SecondaryHeaderFlag> for SecondaryHeaderIndicator {
    /// CCSDS 133.0-B-2 - 3.4.2.3 Secondary Header Indicator
    fn from(secondary_header_flag: SecondaryHeaderFlag) -> Self {
        match secondary_header_flag {
            SecondaryHeaderFlag::Absent => SecondaryHeaderIndicator::Absent,
            SecondaryHeaderFlag::Present => SecondaryHeaderIndicator::Present,
        }
    }
}

/// CCSDS 133.0-B-2 - 3.4.2.4 Data Loss Indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataLossIndicator {
    NoDataLost,
    DataLost,
}

/// CCSDS 133.0-B-2 - 4.1.3.4.3 Packet Sequence Count or Packet Name
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketSequenceCountOrPacketName {
    PacketSequenceCount(u16),
    PacketName(u16),
}

/// CCSDS 133.0-B-2 - 3.4.2.2 APID
pub(crate) fn validate_application_process_identifier(application_process_identifier: u16) -> Result<(), OctetStringServiceError> {
    if application_process_identifier > APPLICATION_PROCESS_IDENTIFIER_MAXIMUM {
        return Err(OctetStringServiceError::InvalidApplicationProcessIdentifier);
    }

    Ok(())
}

/// CCSDS 133.0-B-2 - 3.4.2.1 Octet String
pub(crate) fn validate_octet_string(octet_string: &[u8]) -> Result<(), OctetStringServiceError> {
    if let Err(octet_string_error) = OctetString::new(octet_string) {
        return Err(OctetStringServiceError::OctetStringError(octet_string_error));
    }

    Ok(())
}

/// CCSDS 133.0-B-2 - 4.1.3.4.3 Packet Sequence Count or Packet Name
pub(crate) fn validate_packet_sequence_count_or_packet_name(packet_sequence_count_or_packet_name: PacketSequenceCountOrPacketName) -> Result<(), OctetStringServiceError> {
    let value = match packet_sequence_count_or_packet_name {
        PacketSequenceCountOrPacketName::PacketSequenceCount(packet_sequence_count) => packet_sequence_count,
        PacketSequenceCountOrPacketName::PacketName(packet_name) => packet_name,
    };

    if value > PACKET_SEQUENCE_COUNT_OR_PACKET_NAME_MAXIMUM {
        return Err(OctetStringServiceError::InvalidPacketSequenceCountOrPacketName);
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;
    use crate::service::octet_string_service::SecondaryHeaderIndicator;

    #[test]
    fn converts_between_secondary_header_indicator_and_secondary_header_flag() {
        assert_eq!(SecondaryHeaderFlag::from(SecondaryHeaderIndicator::Absent), SecondaryHeaderFlag::Absent);
        assert_eq!(SecondaryHeaderFlag::from(SecondaryHeaderIndicator::Present), SecondaryHeaderFlag::Present);
        assert_eq!(SecondaryHeaderIndicator::from(SecondaryHeaderFlag::Absent), SecondaryHeaderIndicator::Absent);
        assert_eq!(SecondaryHeaderIndicator::from(SecondaryHeaderFlag::Present), SecondaryHeaderIndicator::Present);
    }
}
