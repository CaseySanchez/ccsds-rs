use crate::service::CommunicationsOperationProcedureParameters;

/// CCSDS 232.1-B-2 - 4.3.2 Alert
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReasonCode {
    Limit,
    Timer,
    Lockout,
    Synchronization,
    ExpectedAcknowledgementFrameSequenceNumber,
    CommunicationsLinkControlWord,
    LowerLayerInterface,
    Terminate,
}

/// CCSDS 232.1-B-2 - 4.3 Asynchronous Notification
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationType {
    Alert(ReasonCode),
    Suspend,
}

/// CCSDS 232.1-B-2 - 3.2.2.2.4 Asynchronous Notifications
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsynchronousNotification<Parameters: CommunicationsOperationProcedureParameters> {
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
    pub notification_type: NotificationType,
}

impl<Parameters: CommunicationsOperationProcedureParameters> AsynchronousNotification<Parameters> {
    /// CCSDS 232.1-B-2 - 3.2.2.2.4 Asynchronous Notifications
    pub fn new(global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier, notification_type: NotificationType) -> Self {
        Self {
            global_virtual_channel_identifier,
            notification_type,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER;
    use crate::function::test::TestParameters;
    use crate::service::asynchronous_notification::AsynchronousNotification;
    use crate::service::asynchronous_notification::NotificationType;
    use crate::service::asynchronous_notification::ReasonCode;

    #[test]
    fn creates_asynchronous_notification() {
        let asynchronous_notification = AsynchronousNotification::<TestParameters>::new(GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, NotificationType::Alert(ReasonCode::Limit));

        assert_eq!(asynchronous_notification.global_virtual_channel_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER);
        assert_eq!(asynchronous_notification.notification_type, NotificationType::Alert(ReasonCode::Limit));
    }
}
