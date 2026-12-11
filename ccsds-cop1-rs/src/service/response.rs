use crate::service::CommunicationsOperationProcedureParameters;

/// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseType {
    AdAccept,
    AdReject,
    BcAccept,
    BcReject,
    BdAccept,
    BdReject,
}

/// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Response<Parameters: CommunicationsOperationProcedureParameters> {
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
    pub response_type: ResponseType,
}

impl<Parameters: CommunicationsOperationProcedureParameters> Response<Parameters> {
    /// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
    pub fn new(global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier, response_type: ResponseType) -> Self {
        Self {
            global_virtual_channel_identifier,
            response_type,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::TestParameters;
    use crate::service::response::Response;
    use crate::service::response::ResponseType;

    #[test]
    fn creates_response() {
        let response = Response::<TestParameters>::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, ResponseType::BcAccept);

        assert_eq!(response.global_virtual_channel_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER);
        assert_eq!(response.response_type, ResponseType::BcAccept);
    }
}
