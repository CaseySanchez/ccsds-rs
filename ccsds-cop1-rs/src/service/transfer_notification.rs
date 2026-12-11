use crate::service::CommunicationsOperationProcedureParameters;

/// CCSDS 232.1-B-2 - 4.4 Transfer Notification
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationType {
    AcceptResponseToRequestToTransferFrameDataUnit,
    RejectResponseToRequestToTransferFrameDataUnit,
    PositiveConfirmResponseToRequestToTransferFrameDataUnit,
    NegativeConfirmResponseToRequestToTransferFrameDataUnit,
}

/// CCSDS 232.1-B-2 - 3.2.2.3.3 Transfer Notifications
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferNotification<Parameters: CommunicationsOperationProcedureParameters> {
    pub request_identifier: Parameters::RequestIdentifier,
    pub global_virtual_channel_identifier: Parameters::GlobalVirtualChannelIdentifier,
    pub notification_type: NotificationType,
}

impl<Parameters: CommunicationsOperationProcedureParameters> TransferNotification<Parameters> {
    /// CCSDS 232.1-B-2 - 3.2.2.3.3 Transfer Notifications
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
    use crate::service::transfer_notification::NotificationType;
    use crate::service::transfer_notification::TransferNotification;

    #[test]
    fn creates_transfer_notification() {
        let transfer_notification = TransferNotification::<TestParameters>::new(1, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER, NotificationType::RejectResponseToRequestToTransferFrameDataUnit);

        assert_eq!(transfer_notification.request_identifier, 1);
        assert_eq!(transfer_notification.global_virtual_channel_identifier, GLOBAL_VIRTUAL_CHANNEL_IDENTIFIER);
        assert_eq!(transfer_notification.notification_type, NotificationType::RejectResponseToRequestToTransferFrameDataUnit);
    }
}
