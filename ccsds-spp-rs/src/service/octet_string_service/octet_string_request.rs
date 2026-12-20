pub use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
pub use crate::service::octet_string_service::OctetStringServiceError;
pub use crate::service::octet_string_service::PacketSequenceCountOrPacketName;
pub use crate::service::octet_string_service::SecondaryHeaderIndicator;

use crate::service::octet_string_service::validate_application_process_identifier;
use crate::service::octet_string_service::validate_octet_string;
use crate::service::octet_string_service::validate_packet_sequence_count_or_packet_name;

/// CCSDS 133.0-B-2 - 3.4.3.2 OCTET_STRING.request
pub struct OctetStringRequest<OctetString> {
    pub octet_string: OctetString,
    pub application_process_identifier: u16,
    pub secondary_header_indicator: SecondaryHeaderIndicator,
    pub packet_type: PacketType,
    pub packet_sequence_count_or_packet_name: Option<PacketSequenceCountOrPacketName>,
}

impl<OctetString: AsRef<[u8]>> OctetStringRequest<OctetString> {
    /// CCSDS 133.0-B-2 - 3.4.3.2.2 Semantics
    pub fn new(octet_string: OctetString, application_process_identifier: u16, secondary_header_indicator: SecondaryHeaderIndicator, packet_type: PacketType, packet_sequence_count_or_packet_name: Option<PacketSequenceCountOrPacketName>) -> Result<Self, OctetStringServiceError> {
        if let Err(octet_string_service_error) = validate_octet_string(octet_string.as_ref()) {
            return Err(octet_string_service_error);
        }

        if let Err(octet_string_service_error) = validate_application_process_identifier(application_process_identifier) {
            return Err(octet_string_service_error);
        }

        if packet_type == PacketType::Telecommand && packet_sequence_count_or_packet_name.is_none() {
            return Err(OctetStringServiceError::MissingPacketSequenceCountOrPacketName);
        }

        if let Some(packet_sequence_count_or_packet_name) = packet_sequence_count_or_packet_name
            && let Err(octet_string_service_error) = validate_packet_sequence_count_or_packet_name(packet_sequence_count_or_packet_name)
        {
            return Err(octet_string_service_error);
        }

        Ok(Self {
            octet_string,
            application_process_identifier,
            secondary_header_indicator,
            packet_type,
            packet_sequence_count_or_packet_name,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
    use crate::service::octet_string_service::OctetStringServiceError;
    use crate::service::octet_string_service::PacketSequenceCountOrPacketName;
    use crate::service::octet_string_service::SecondaryHeaderIndicator;
    use crate::service::octet_string_service::octet_string_request::OctetStringRequest;
    use crate::service_data_unit::octet_string::OctetStringError;

    #[test]
    fn accepts_telemetry_without_packet_sequence_count_or_packet_name() {
        let buffer = [0xDE, 0xAD];

        assert!(OctetStringRequest::new(buffer.as_slice(), 0x123, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None).is_ok());
    }

    #[test]
    fn accepts_telecommand_with_packet_sequence_count_or_packet_name() {
        let buffer = [0xDE, 0xAD];

        assert!(OctetStringRequest::new(buffer.as_slice(), 0x123, SecondaryHeaderIndicator::Present, PacketType::Telecommand, Some(PacketSequenceCountOrPacketName::PacketSequenceCount(0x3FFF))).is_ok());
        assert!(OctetStringRequest::new(buffer.as_slice(), 0x123, SecondaryHeaderIndicator::Present, PacketType::Telecommand, Some(PacketSequenceCountOrPacketName::PacketName(0x0000))).is_ok());
    }

    #[test]
    fn rejects_telecommand_without_packet_sequence_count_or_packet_name() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(OctetStringRequest::new(buffer.as_slice(), 0x123, SecondaryHeaderIndicator::Absent, PacketType::Telecommand, None).err(), Some(OctetStringServiceError::MissingPacketSequenceCountOrPacketName));
    }

    #[test]
    fn accepts_telemetry_with_packet_sequence_count_or_packet_name() {
        let buffer = [0xDE, 0xAD];

        assert!(OctetStringRequest::new(buffer.as_slice(), 0x123, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, Some(PacketSequenceCountOrPacketName::PacketSequenceCount(0x0001))).is_ok());
    }

    #[test]
    fn rejects_invalid_packet_sequence_count_or_packet_name() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(OctetStringRequest::new(buffer.as_slice(), 0x123, SecondaryHeaderIndicator::Absent, PacketType::Telecommand, Some(PacketSequenceCountOrPacketName::PacketSequenceCount(0x4000))).err(), Some(OctetStringServiceError::InvalidPacketSequenceCountOrPacketName));
    }

    #[test]
    fn rejects_empty_octet_string() {
        let buffer: [u8; 0] = [];

        assert_eq!(OctetStringRequest::new(buffer.as_slice(), 0x123, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None).err(), Some(OctetStringServiceError::OctetStringError(OctetStringError::InvalidLength)));
    }

    #[test]
    fn rejects_invalid_application_process_identifier() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(OctetStringRequest::new(buffer.as_slice(), 0x800, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None).err(), Some(OctetStringServiceError::InvalidApplicationProcessIdentifier));
    }
}
