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

impl<Parameters: TcSpaceDataLinkProtocolParameters> DirectiveNotifyIndication<Parameters> {
    /// CCSDS 232.0-B-4 - 3.9.3.3 Directive_Notify.indication
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, directive_identifier: Parameters::DirectiveIdentifier, notification_type: NotificationType) -> Self {
        Self { global_virtual_channel_identifier, directive_identifier, notification_type }
    }
}

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::service::directive_notification::NotificationType;

    use crate::service::communications_operation_procedure_management_service::directive_notify_indication::DirectiveNotifyIndication;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    #[test]
    fn holds_parameters() {
        let directive_notify_indication = DirectiveNotifyIndication::<TestParameters>::new(global_virtual_channel_identifier(1, 2), 9, NotificationType::AcceptResponseToDirective);

        assert_eq!(directive_notify_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(directive_notify_indication.directive_identifier, 9);
        assert_eq!(directive_notify_indication.notification_type, NotificationType::AcceptResponseToDirective);
    }
}
