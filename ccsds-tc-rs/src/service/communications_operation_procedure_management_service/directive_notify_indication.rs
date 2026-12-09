use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;

/// CCSDS 232.0-B-4 - 3.9.3.3 Directive_Notify.indication
pub struct DirectiveNotifyIndication<Parameters: TcSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub directive_identifier: Parameters::DirectiveIdentifier,
    pub notification_type: Parameters::NotificationType,
}

#[cfg(test)]
mod test {
    use crate::service::communications_operation_procedure_management_service::directive_notify_indication::DirectiveNotifyIndication;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    #[test]
    fn holds_parameters() {
        let directive_notify_indication: DirectiveNotifyIndication<TestParameters> = DirectiveNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), directive_identifier: 9, notification_type: 1 };

        assert_eq!(directive_notify_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
