use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::VerificationStatusCode;
use crate::service_data_unit::octet_stream_data::octet_stream_data::OctetStreamData;

/// CCSDS 732.1-B-3 - 3.7.3.3 OCTET_STREAM.indication
pub struct OctetStreamIndication<'a> {
    pub octet_stream_data: OctetStreamData<'a>,
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub octet_stream_data_loss_flag: Option<bool>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

#[cfg(test)]
mod test {
    use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_indication::OctetStreamIndication;
    use crate::service::test::global_multiplexer_access_point_identifier;
    use crate::service_data_unit::octet_stream_data::octet_stream_data::OctetStreamData;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let octet_stream_indication = OctetStreamIndication { octet_stream_data: OctetStreamData::new(&BUFFER), global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(1, 2, 3), octet_stream_data_loss_flag: Some(false), verification_status_code: None };

        assert_eq!(octet_stream_indication.octet_stream_data.buffer, &BUFFER);
        assert_eq!(octet_stream_indication.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(octet_stream_indication.octet_stream_data_loss_flag, Some(false));
        assert_eq!(octet_stream_indication.verification_status_code, None);
    }
}
