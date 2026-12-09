use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;

/// CCSDS 232.0-B-4 - 3.9.3.2 Directive.request
pub struct DirectiveRequest<Parameters: TcSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub directive_identifier: Parameters::DirectiveIdentifier,
    pub directive_type: Parameters::DirectiveType,
    pub directive_qualifier: Parameters::DirectiveQualifier,
}

#[cfg(test)]
mod test {
    use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    #[test]
    fn holds_parameters() {
        let directive_request: DirectiveRequest<TestParameters> = DirectiveRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), directive_identifier: 9, directive_type: 2, directive_qualifier: 4 };

        assert_eq!(directive_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
