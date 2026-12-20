use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::QualityOfService;
use crate::service::UslpSpaceDataLinkProtocolParameters;

/// CCSDS 732.1-B-3 - 3.7.3.2 OCTET_STREAM.request
pub struct OctetStreamRequest<OctetStreamDataBuffer, Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub octet_stream_data: OctetStreamDataBuffer,
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub quality_of_service: QualityOfService,
}

impl<OctetStreamDataBuffer: AsRef<[u8]>, Parameters: UslpSpaceDataLinkProtocolParameters> OctetStreamRequest<OctetStreamDataBuffer, Parameters> {
    /// CCSDS 732.1-B-3 - 3.7.3.2 OCTET_STREAM.request
    pub fn new(octet_stream_data: OctetStreamDataBuffer, global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier, quality_of_service: QualityOfService) -> Self {
        Self { octet_stream_data, global_multiplexer_access_point_identifier, service_data_unit_identifier, quality_of_service }
    }
}

#[cfg(test)]
mod test {
    use crate::service::QualityOfService;
    use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_request::OctetStreamRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_multiplexer_access_point_identifier;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let octet_stream_request = OctetStreamRequest::<_, TestParameters>::new(&BUFFER, global_multiplexer_access_point_identifier(1, 2, 3), 9, QualityOfService::Expedited);

        assert_eq!(octet_stream_request.octet_stream_data, &BUFFER);
        assert_eq!(octet_stream_request.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(octet_stream_request.service_data_unit_identifier, 9);
        assert_eq!(octet_stream_request.quality_of_service, QualityOfService::Expedited);
    }
}
