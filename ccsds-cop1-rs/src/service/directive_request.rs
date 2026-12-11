use crate::service::CommunicationsOperationProcedureParameters;

/// CCSDS 232.1-B-2 - 4.1 Directive Request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectiveType {
    InitiateAdServiceWithoutCommunicationsLinkControlWordCheck,
    InitiateAdServiceWithCommunicationsLinkControlWordCheck,
    InitiateAdServiceWithUnlock,
    InitiateAdServiceWithSetReceiverFrameSequenceNumber(u8),
    TerminateAdService,
    ResumeAdService,
    SetTransmitterFrameSequenceNumber(u8),
    SetFopSlidingWindowWidth(u8),
    SetTimerInitialValue(u32),
    SetTransmissionLimit(u32),
    SetTimeoutType(u8),
}

/// CCSDS 232.1-B-2 - 3.2.2.2.2 Directive Requests
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectiveRequest<Parameters: CommunicationsOperationProcedureParameters> {
    pub request_identifier: Parameters::RequestIdentifier,
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
    pub directive_type: DirectiveType,
}

impl<Parameters: CommunicationsOperationProcedureParameters> DirectiveRequest<Parameters> {
    /// CCSDS 232.1-B-2 - 3.2.2.2.2 Directive Requests
    pub fn new(request_identifier: Parameters::RequestIdentifier, global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier, directive_type: DirectiveType) -> Self {
        Self {
            request_identifier,
            global_virtual_channel_identifier,
            directive_type,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::TestParameters;
    use crate::service::directive_request::DirectiveRequest;
    use crate::service::directive_request::DirectiveType;

    #[test]
    fn creates_directive_request() {
        let directive_request = DirectiveRequest::<TestParameters>::new(1, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, DirectiveType::SetFopSlidingWindowWidth(3));

        assert_eq!(directive_request.request_identifier, 1);
        assert_eq!(directive_request.global_virtual_channel_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER);
        assert_eq!(directive_request.directive_type, DirectiveType::SetFopSlidingWindowWidth(3));
    }
}
