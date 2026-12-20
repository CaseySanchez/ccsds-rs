use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::QualityOfService;
use crate::service::UslpSpaceDataLinkProtocolParameters;

/// CCSDS 732.1-B-3 - 3.3.3.2 MAPP.request
pub struct MultiplexerAccessPointPacketRequest<PacketBuffer, Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub packet: PacketBuffer,
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub packet_version_number: u8,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub quality_of_service: QualityOfService,
}

impl<PacketBuffer: AsRef<[u8]>, Parameters: UslpSpaceDataLinkProtocolParameters> MultiplexerAccessPointPacketRequest<PacketBuffer, Parameters> {
    /// CCSDS 732.1-B-3 - 3.3.3.2 MAPP.request
    pub fn new(packet: PacketBuffer, global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, packet_version_number: u8, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier, quality_of_service: QualityOfService) -> Self {
        Self { packet, global_multiplexer_access_point_identifier, packet_version_number, service_data_unit_identifier, quality_of_service }
    }
}

#[cfg(test)]
mod test {
    use crate::service::QualityOfService;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_multiplexer_access_point_identifier;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let multiplexer_access_point_packet_request = MultiplexerAccessPointPacketRequest::<_, TestParameters>::new(&BUFFER, global_multiplexer_access_point_identifier(1, 2, 3), 7, 9, QualityOfService::Expedited);

        assert_eq!(multiplexer_access_point_packet_request.packet, &BUFFER);
        assert_eq!(multiplexer_access_point_packet_request.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(multiplexer_access_point_packet_request.packet_version_number, 7);
        assert_eq!(multiplexer_access_point_packet_request.service_data_unit_identifier, 9);
        assert_eq!(multiplexer_access_point_packet_request.quality_of_service, QualityOfService::Expedited);
    }
}
