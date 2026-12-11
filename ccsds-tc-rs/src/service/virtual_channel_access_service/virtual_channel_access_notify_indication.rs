use ccsds_cop1_rs::service::transfer_notification::NotificationType;

use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;

/// CCSDS 232.0-B-4 - 3.6.3.3 VCA_Notify.indication
pub struct VirtualChannelAccessNotifyIndication<Parameters: TcSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub service_type: ServiceType,
    pub notification_type: NotificationType,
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
        let virtual_channel_access_notify_indication: VirtualChannelAccessNotifyIndication<TestParameters> = VirtualChannelAccessNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), service_data_unit_identifier: 7, service_type: ServiceType::Expedited, notification_type: NotificationType::AcceptResponseToRequestToTransferFrameDataUnit };

        assert_eq!(virtual_channel_access_notify_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
