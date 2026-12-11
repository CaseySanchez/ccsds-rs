use ccsds_cop1_rs::service::transfer_notification::NotificationType;

use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;

/// CCSDS 232.0-B-4 - 3.3.3.3 MAPP_Notify.indication
pub struct MultiplexerAccessPointPacketNotifyIndication<Parameters: TcSpaceDataLinkProtocolParameters> {
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub multiplexer_access_point_identifier: u8,
    pub packet_version_number: u8,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub service_type: ServiceType,
    pub notification_type: NotificationType,
}

impl<Parameters: TcSpaceDataLinkProtocolParameters> MultiplexerAccessPointPacketNotifyIndication<Parameters> {
    /// CCSDS 232.0-B-4 - 3.3.3.3 MAPP_Notify.indication
    pub fn new(global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, multiplexer_access_point_identifier: u8, packet_version_number: u8, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier, service_type: ServiceType, notification_type: NotificationType) -> Result<Self, ServiceError> {
        if multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidMultiplexerAccessPointIdentifier);
        }

        Ok(Self { global_virtual_channel_identifier, multiplexer_access_point_identifier, packet_version_number, service_data_unit_identifier, service_type, notification_type })
    }
}

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::service::transfer_notification::NotificationType;

    use crate::service::ServiceError;
    use crate::service::ServiceType;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_notify_indication::MultiplexerAccessPointPacketNotifyIndication;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;

    #[test]
    fn validates_multiplexer_access_point_identifier() {

        match MultiplexerAccessPointPacketNotifyIndication::<TestParameters>::new(global_virtual_channel_identifier(1, 2), 3, 0, 7, ServiceType::Expedited, NotificationType::AcceptResponseToRequestToTransferFrameDataUnit) {
            Ok(multiplexer_access_point_packet_notify_indication) => assert_eq!(multiplexer_access_point_packet_notify_indication.multiplexer_access_point_identifier, 3),
            Err(_) => panic!("invalid multiplexer access point packet notify indication"),
        }

        assert!(matches!(MultiplexerAccessPointPacketNotifyIndication::<TestParameters>::new(global_virtual_channel_identifier(1, 2), 64, 0, 7, ServiceType::Expedited, NotificationType::AcceptResponseToRequestToTransferFrameDataUnit), Err(ServiceError::InvalidMultiplexerAccessPointIdentifier)));
    }
}
