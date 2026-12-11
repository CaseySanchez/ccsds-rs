use crate::service::CommunicationsOperationProcedureParameters;

/// CCSDS 232.1-B-2 - 4.2 Directive Notification
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationType {
    AcceptResponseToDirective,
    RejectResponseToDirective,
    PositiveConfirmResponseToDirective,
    NegativeConfirmResponseToDirective,
}

/// CCSDS 232.1-B-2 - 3.2.2.2.3 Directive Notifications
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectiveNotification<Parameters: CommunicationsOperationProcedureParameters> {
    pub request_identifier: Parameters::RequestIdentifier,
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
    pub notification_type: NotificationType,
}

impl<Parameters: CommunicationsOperationProcedureParameters> DirectiveNotification<Parameters> {
    /// CCSDS 232.1-B-2 - 3.2.2.2.3 Directive Notifications
    pub fn new(request_identifier: Parameters::RequestIdentifier, global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier, notification_type: NotificationType) -> Self {
        Self {
            request_identifier,
            global_virtual_channel_identifier,
            notification_type,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::TestParameters;
    use crate::service::directive_notification::DirectiveNotification;
    use crate::service::directive_notification::NotificationType;

    #[test]
    fn creates_directive_notification() {
        let directive_notification = DirectiveNotification::<TestParameters>::new(1, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, NotificationType::AcceptResponseToDirective);

        assert_eq!(directive_notification.request_identifier, 1);
        assert_eq!(directive_notification.global_virtual_channel_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER);
        assert_eq!(directive_notification.notification_type, NotificationType::AcceptResponseToDirective);
    }
}
