use ccsds_cop1_rs::service::transfer_notification::NotificationType;

use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;

/// CCSDS 232.0-B-4 - 3.4.3.3 VCP_Notify.indication
pub struct VirtualChannelPacketNotifyIndication<Parameters: TcSpaceDataLinkProtocolParameters> {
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
        let virtual_channel_packet_notify_indication: VirtualChannelPacketNotifyIndication<TestParameters> = VirtualChannelPacketNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), packet_version_number: 0, service_data_unit_identifier: 7, service_type: ServiceType::Expedited, notification_type: NotificationType::AcceptResponseToRequestToTransferFrameDataUnit };

        assert_eq!(virtual_channel_packet_notify_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
