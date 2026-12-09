use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;

/// CCSDS 232.0-B-4 - 3.9.3.4 Async_Notify.indication
pub struct AsyncNotifyIndication<Parameters: TcSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub notification_type: Parameters::NotificationType,
    pub notification_qualifier: Parameters::NotificationQualifier,
}

#[cfg(test)]
mod test {
    use crate::service::communications_operation_procedure_management_service::async_notify_indication::AsyncNotifyIndication;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    #[test]
    fn holds_parameters() {
        let async_notify_indication: AsyncNotifyIndication<TestParameters> = AsyncNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), notification_type: 1, notification_qualifier: 5 };

        assert_eq!(async_notify_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
