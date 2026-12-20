use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::VerificationStatusCode;

/// CCSDS 732.1-B-3 - 3.7.3.3 OCTET_STREAM.indication
pub struct OctetStreamIndication<OctetStreamDataBuffer> {
    pub octet_stream_data: OctetStreamDataBuffer,
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub octet_stream_data_loss_flag: Option<bool>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

impl<OctetStreamDataBuffer: AsRef<[u8]>> OctetStreamIndication<OctetStreamDataBuffer> {
    /// CCSDS 732.1-B-3 - 3.7.3.3 OCTET_STREAM.indication
    pub fn new(octet_stream_data: OctetStreamDataBuffer, global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, octet_stream_data_loss_flag: Option<bool>, verification_status_code: Option<VerificationStatusCode>) -> Self {
        Self { octet_stream_data, global_multiplexer_access_point_identifier, octet_stream_data_loss_flag, verification_status_code }
    }
}

#[cfg(test)]
mod test {
    use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_indication::OctetStreamIndication;
    use crate::service::test::global_multiplexer_access_point_identifier;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let octet_stream_indication = OctetStreamIndication::new(&BUFFER, global_multiplexer_access_point_identifier(1, 2, 3), Some(false), None);

        assert_eq!(octet_stream_indication.octet_stream_data, &BUFFER);
        assert_eq!(octet_stream_indication.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(octet_stream_indication.octet_stream_data_loss_flag, Some(false));
        assert_eq!(octet_stream_indication.verification_status_code, None);
    }
}
