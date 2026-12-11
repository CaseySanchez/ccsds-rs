use ccsds_cop1_rs::service::directive_notification::NotificationType;

use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;

/// CCSDS 232.0-B-4 - 3.9.3.3 Directive_Notify.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectiveNotifyIndication<Parameters: TcSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub directive_identifier: Parameters::DirectiveIdentifier,
    pub notification_type: NotificationType,
}

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::service::directive_notification::NotificationType;

    use crate::service::communications_operation_procedure_management_service::directive_notify_indication::DirectiveNotifyIndication;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    #[test]
    fn holds_parameters() {
        let directive_notify_indication: DirectiveNotifyIndication<TestParameters> = DirectiveNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), directive_identifier: 9, notification_type: NotificationType::AcceptResponseToDirective };

        assert_eq!(directive_notify_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(directive_notify_indication.directive_identifier, 9);
        assert_eq!(directive_notify_indication.notification_type, NotificationType::AcceptResponseToDirective);
    }
}
