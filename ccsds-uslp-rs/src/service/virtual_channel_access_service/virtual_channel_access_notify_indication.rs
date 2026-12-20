use ccsds_cop1_rs::service::transfer_notification::NotificationType;

use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;

/// CCSDS 732.1-B-3 - 3.6.4.3 VCA_Notify.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelAccessNotifyIndication<Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub service_type: ServiceType,
    pub notification_type: NotificationType,
}

impl<Parameters: UslpSpaceDataLinkProtocolParameters> VirtualChannelAccessNotifyIndication<Parameters> {
    /// CCSDS 732.1-B-3 - 3.6.4.3 VCA_Notify.indication
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier, service_type: ServiceType, notification_type: NotificationType) -> Self {
        Self { global_virtual_channel_identifier, service_data_unit_identifier, service_type, notification_type }
    }
}

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::service::transfer_notification::NotificationType;

    use crate::service::ServiceType;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_notify_indication::VirtualChannelAccessNotifyIndication;

    #[test]
    fn holds_parameters() {
        let virtual_channel_access_notify_indication = VirtualChannelAccessNotifyIndication::<TestParameters>::new(global_virtual_channel_identifier(1, 2), 9, ServiceType::Expedited, NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit);

        assert_eq!(virtual_channel_access_notify_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(virtual_channel_access_notify_indication.service_data_unit_identifier, 9);
        assert_eq!(virtual_channel_access_notify_indication.service_type, ServiceType::Expedited);
        assert_eq!(virtual_channel_access_notify_indication.notification_type, NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit);
    }
}
