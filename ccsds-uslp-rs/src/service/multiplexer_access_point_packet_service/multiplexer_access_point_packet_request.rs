use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::QualityOfService;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service_data_unit::packet::packet::Packet;

/// CCSDS 732.1-B-3 - 3.3.3.2 MAPP.request
pub struct MultiplexerAccessPointPacketRequest<'a, Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub packet: Packet<'a>,
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub packet_version_number: u8,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub quality_of_service: QualityOfService,
}

#[cfg(test)]
mod test {
    use crate::service::QualityOfService;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_multiplexer_access_point_identifier;
    use crate::service_data_unit::packet::packet::Packet;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let multiplexer_access_point_packet_request: MultiplexerAccessPointPacketRequest<'_, TestParameters> = MultiplexerAccessPointPacketRequest { packet: Packet::new(&BUFFER), global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(1, 2, 3), packet_version_number: 7, service_data_unit_identifier: 9, quality_of_service: QualityOfService::Expedited };

        assert_eq!(multiplexer_access_point_packet_request.packet.buffer, &BUFFER);
        assert_eq!(multiplexer_access_point_packet_request.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(multiplexer_access_point_packet_request.packet_version_number, 7);
        assert_eq!(multiplexer_access_point_packet_request.service_data_unit_identifier, 9);
        assert_eq!(multiplexer_access_point_packet_request.quality_of_service, QualityOfService::Expedited);
    }
}
