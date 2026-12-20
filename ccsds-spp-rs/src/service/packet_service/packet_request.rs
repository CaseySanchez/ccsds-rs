pub use crate::service::packet_service::PacketServiceError;

use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;
use crate::service::packet_service::validate_application_process_identifier;

/// CCSDS 133.0-B-2 - 3.3.3.2 PACKET.request
pub struct PacketRequest<SpacePacketBuffer, QualityOfServiceRequirement> {
    pub space_packet: SpacePacketBuffer,
    pub application_process_identifier: u16,
    pub quality_of_service_requirement: Option<QualityOfServiceRequirement>,
}

impl<SpacePacketBuffer: AsRef<[u8]>, QualityOfServiceRequirement> PacketRequest<SpacePacketBuffer, QualityOfServiceRequirement> {
    /// CCSDS 133.0-B-2 - 3.3.3.2.2 Semantics
    pub fn new(space_packet: SpacePacketBuffer, application_process_identifier: u16, quality_of_service_requirement: Option<QualityOfServiceRequirement>) -> Result<Self, PacketServiceError> {
        let space_packet_view = match SpacePacket::new(space_packet.as_ref()) {
            Ok(space_packet_view) => space_packet_view,
            Err(space_packet_error) => return Err(PacketServiceError::SpacePacketError(space_packet_error)),
        };

        if let Err(space_packet_error) = space_packet_view.validate() {
            return Err(PacketServiceError::SpacePacketError(space_packet_error));
        }

        if let Err(packet_service_error) = validate_application_process_identifier(application_process_identifier) {
            return Err(packet_service_error);
        }

        Ok(Self {
            space_packet,
            application_process_identifier,
            quality_of_service_requirement,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::space_packet::SpacePacketError;
    use crate::service::packet_service::PacketServiceError;
    use crate::service::packet_service::packet_request::PacketRequest;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum TransferService {
        TypeA,
    }

    #[test]
    fn accepts_valid_parameters() {
        let buffer = [0x11, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        match PacketRequest::new(buffer, 0x123, Some(TransferService::TypeA)) {
            Ok(packet_request) => {
                assert_eq!(packet_request.application_process_identifier, 0x123);
                assert_eq!(packet_request.quality_of_service_requirement, Some(TransferService::TypeA));
            },
            Err(packet_service_error) => panic!("invalid packet request: {:?}", packet_service_error),
        }
    }

    #[test]
    fn rejects_invalid_application_process_identifier() {
        let buffer = [0x11, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        assert_eq!(PacketRequest::<_, ()>::new(buffer, 0x800, None).err(), Some(PacketServiceError::InvalidApplicationProcessIdentifier));
    }

    #[test]
    fn rejects_invalid_space_packet_length() {
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x00];

        assert_eq!(PacketRequest::<_, ()>::new(buffer, 0x123, None).err(), Some(PacketServiceError::SpacePacketError(SpacePacketError::InvalidLength)));
    }

    #[test]
    fn rejects_nonconforming_space_packet() {
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE];

        assert_eq!(PacketRequest::new(buffer, 0x123, Some(TransferService::TypeA)).err(), Some(PacketServiceError::SpacePacketError(SpacePacketError::PacketDataLengthMismatch)));
    }
}
