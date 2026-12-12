use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::QualityOfService;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service_data_unit::octet_stream_data::octet_stream_data::OctetStreamData;

/// CCSDS 732.1-B-3 - 3.7.3.2 OCTET_STREAM.request
pub struct OctetStreamRequest<'a, Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub octet_stream_data: OctetStreamData<'a>,
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub quality_of_service: QualityOfService,
}

#[cfg(test)]
mod test {
    use crate::service::QualityOfService;
    use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_request::OctetStreamRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_multiplexer_access_point_identifier;
    use crate::service_data_unit::octet_stream_data::octet_stream_data::OctetStreamData;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let octet_stream_request: OctetStreamRequest<'_, TestParameters> = OctetStreamRequest { octet_stream_data: OctetStreamData::new(&BUFFER), global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(1, 2, 3), service_data_unit_identifier: 9, quality_of_service: QualityOfService::Expedited };

        assert_eq!(octet_stream_request.octet_stream_data.buffer, &BUFFER);
        assert_eq!(octet_stream_request.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(octet_stream_request.service_data_unit_identifier, 9);
        assert_eq!(octet_stream_request.quality_of_service, QualityOfService::Expedited);
    }
}
