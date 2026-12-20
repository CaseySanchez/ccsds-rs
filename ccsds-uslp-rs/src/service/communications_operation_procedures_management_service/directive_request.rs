use ccsds_cop1_rs::service::directive_request::DirectiveType;

use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::UslpSpaceDataLinkProtocolParameters;

/// CCSDS 732.1-B-3 - 3.12.3.2 Directive.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectiveRequest<Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub directive_identifier: Parameters::DirectiveIdentifier,
    pub directive_type: DirectiveType,
}

impl<Parameters: UslpSpaceDataLinkProtocolParameters> DirectiveRequest<Parameters> {
    /// CCSDS 732.1-B-3 - 3.12.3.2 Directive.request
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, directive_identifier: Parameters::DirectiveIdentifier, directive_type: DirectiveType) -> Self {
        Self { global_virtual_channel_identifier, directive_identifier, directive_type }
    }
}

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::service::directive_request::DirectiveType;

    use crate::service::communications_operation_procedures_management_service::directive_request::DirectiveRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    #[test]
    fn holds_parameters() {
        let directive_request = DirectiveRequest::<TestParameters>::new(global_virtual_channel_identifier(1, 2), 9, DirectiveType::SetFopSlidingWindowWidth(4));

        assert_eq!(directive_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(directive_request.directive_identifier, 9);
        assert_eq!(directive_request.directive_type, DirectiveType::SetFopSlidingWindowWidth(4));
    }
}
