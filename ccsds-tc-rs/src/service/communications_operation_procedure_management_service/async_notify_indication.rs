use ccsds_cop1_rs::service::asynchronous_notification::NotificationType;

use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 232.0-B-4 - 3.9.3.4 Async_Notify.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsyncNotifyIndication {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub notification_type: NotificationType,
}

impl AsyncNotifyIndication {
    /// CCSDS 232.0-B-4 - 3.9.3.4 Async_Notify.indication
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, notification_type: NotificationType) -> Self {
        Self { global_virtual_channel_identifier, notification_type }
    }
}

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::service::asynchronous_notification::NotificationType;
    use ccsds_cop1_rs::service::asynchronous_notification::ReasonCode;

    use crate::service::communications_operation_procedure_management_service::async_notify_indication::AsyncNotifyIndication;
    use crate::service::test::global_virtual_channel_identifier;

    #[test]
    fn holds_parameters() {
        let async_notify_indication = AsyncNotifyIndication::new(global_virtual_channel_identifier(1, 2), NotificationType::Alert(ReasonCode::Limit));

        assert_eq!(async_notify_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(async_notify_indication.notification_type, NotificationType::Alert(ReasonCode::Limit));
    }
}
