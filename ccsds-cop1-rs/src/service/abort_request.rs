use crate::service::CommunicationsOperationProcedureParameters;

/// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbortRequest<Parameters: CommunicationsOperationProcedureParameters> {
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
}

impl<Parameters: CommunicationsOperationProcedureParameters> AbortRequest<Parameters> {
    /// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
    pub fn new(global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier) -> Self {
        Self { global_virtual_channel_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::TestParameters;
    use crate::service::abort_request::AbortRequest;

    #[test]
    fn creates_abort_request() {
        let abort_request = AbortRequest::<TestParameters>::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER);

        assert_eq!(abort_request.global_virtual_channel_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER);
    }
}
