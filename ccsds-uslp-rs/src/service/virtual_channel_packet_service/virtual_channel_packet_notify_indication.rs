use ccsds_cop1_rs::service::transfer_notification::NotificationType;

use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;

/// CCSDS 732.1-B-3 - 3.4.3.3 VCP_Notify.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelPacketNotifyIndication<Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub packet_version_number: u8,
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
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_notify_indication::VirtualChannelPacketNotifyIndication;

    #[test]
    fn holds_parameters() {
        let virtual_channel_packet_notify_indication: VirtualChannelPacketNotifyIndication<TestParameters> = VirtualChannelPacketNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), packet_version_number: 7, service_data_unit_identifier: 9, service_type: ServiceType::Expedited, notification_type: NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit };

        assert_eq!(virtual_channel_packet_notify_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(virtual_channel_packet_notify_indication.packet_version_number, 7);
        assert_eq!(virtual_channel_packet_notify_indication.service_data_unit_identifier, 9);
        assert_eq!(virtual_channel_packet_notify_indication.service_type, ServiceType::Expedited);
        assert_eq!(virtual_channel_packet_notify_indication.notification_type, NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit);
    }
}
