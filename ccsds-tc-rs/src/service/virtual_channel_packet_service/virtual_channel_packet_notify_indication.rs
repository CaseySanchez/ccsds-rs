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

impl<Parameters: TcSpaceDataLinkProtocolParameters> VirtualChannelPacketNotifyIndication<Parameters> {
    /// CCSDS 232.0-B-4 - 3.4.3.3 VCP_Notify.indication
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, packet_version_number: u8, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier, service_type: ServiceType, notification_type: NotificationType) -> Self {
        Self { global_virtual_channel_identifier, packet_version_number, service_data_unit_identifier, service_type, notification_type }
    }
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
        let virtual_channel_packet_notify_indication = VirtualChannelPacketNotifyIndication::<TestParameters>::new(global_virtual_channel_identifier(1, 2), 0, 7, ServiceType::Expedited, NotificationType::AcceptResponseToRequestToTransferFrameDataUnit);

        assert_eq!(virtual_channel_packet_notify_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
