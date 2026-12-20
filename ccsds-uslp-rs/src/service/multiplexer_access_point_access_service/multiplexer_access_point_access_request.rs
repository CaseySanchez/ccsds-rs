use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::QualityOfService;
use crate::service::UslpSpaceDataLinkProtocolParameters;

/// CCSDS 732.1-B-3 - 3.5.3.2 MAPA.request
pub struct MultiplexerAccessPointAccessRequest<MultiplexerAccessPointAccessServiceDataUnitBuffer, Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub multiplexer_access_point_access_service_data_unit: MultiplexerAccessPointAccessServiceDataUnitBuffer,
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub quality_of_service: QualityOfService,
}

impl<MultiplexerAccessPointAccessServiceDataUnitBuffer: AsRef<[u8]>, Parameters: UslpSpaceDataLinkProtocolParameters> MultiplexerAccessPointAccessRequest<MultiplexerAccessPointAccessServiceDataUnitBuffer, Parameters> {
    /// CCSDS 732.1-B-3 - 3.5.3.2 MAPA.request
    pub fn new(multiplexer_access_point_access_service_data_unit: MultiplexerAccessPointAccessServiceDataUnitBuffer, global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier, quality_of_service: QualityOfService) -> Self {
        Self { multiplexer_access_point_access_service_data_unit, global_multiplexer_access_point_identifier, service_data_unit_identifier, quality_of_service }
    }
}

#[cfg(test)]
mod test {
    use crate::service::QualityOfService;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_multiplexer_access_point_identifier;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let multiplexer_access_point_access_request = MultiplexerAccessPointAccessRequest::<_, TestParameters>::new(&BUFFER, global_multiplexer_access_point_identifier(1, 2, 3), 9, QualityOfService::Expedited);

        assert_eq!(multiplexer_access_point_access_request.multiplexer_access_point_access_service_data_unit, &BUFFER);
        assert_eq!(multiplexer_access_point_access_request.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(multiplexer_access_point_access_request.service_data_unit_identifier, 9);
        assert_eq!(multiplexer_access_point_access_request.quality_of_service, QualityOfService::Expedited);
    }
}
