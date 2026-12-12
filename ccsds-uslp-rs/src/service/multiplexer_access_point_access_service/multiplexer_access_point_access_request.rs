use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::QualityOfService;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service_data_unit::multiplexer_access_point_access_service_data_unit::multiplexer_access_point_access_service_data_unit::MultiplexerAccessPointAccessServiceDataUnit;

/// CCSDS 732.1-B-3 - 3.5.3.2 MAPA.request
pub struct MultiplexerAccessPointAccessRequest<'a, Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub multiplexer_access_point_access_service_data_unit: MultiplexerAccessPointAccessServiceDataUnit<'a>,
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub quality_of_service: QualityOfService,
}

#[cfg(test)]
mod test {
    use crate::service::QualityOfService;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_multiplexer_access_point_identifier;
    use crate::service_data_unit::multiplexer_access_point_access_service_data_unit::multiplexer_access_point_access_service_data_unit::MultiplexerAccessPointAccessServiceDataUnit;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let multiplexer_access_point_access_request: MultiplexerAccessPointAccessRequest<'_, TestParameters> = MultiplexerAccessPointAccessRequest { multiplexer_access_point_access_service_data_unit: MultiplexerAccessPointAccessServiceDataUnit::new(&BUFFER), global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(1, 2, 3), service_data_unit_identifier: 9, quality_of_service: QualityOfService::Expedited };

        assert_eq!(multiplexer_access_point_access_request.multiplexer_access_point_access_service_data_unit.buffer, &BUFFER);
        assert_eq!(multiplexer_access_point_access_request.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(multiplexer_access_point_access_request.service_data_unit_identifier, 9);
        assert_eq!(multiplexer_access_point_access_request.quality_of_service, QualityOfService::Expedited);
    }
}
