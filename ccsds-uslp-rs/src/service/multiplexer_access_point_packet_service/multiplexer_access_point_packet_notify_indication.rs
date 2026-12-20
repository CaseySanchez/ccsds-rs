use ccsds_cop1_rs::service::transfer_notification::NotificationType;

use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::QualityOfService;
use crate::service::UslpSpaceDataLinkProtocolParameters;

/// CCSDS 732.1-B-3 - 3.3.3.3 MAPP_Notify.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiplexerAccessPointPacketNotifyIndication<Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub packet_version_number: u8,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub quality_of_service: QualityOfService,
    pub notification_type: NotificationType,
}

impl<Parameters: UslpSpaceDataLinkProtocolParameters> MultiplexerAccessPointPacketNotifyIndication<Parameters> {
    /// CCSDS 732.1-B-3 - 3.3.3.3 MAPP_Notify.indication
    pub fn new(global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, packet_version_number: u8, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier, quality_of_service: QualityOfService, notification_type: NotificationType) -> Self {
        Self { global_multiplexer_access_point_identifier, packet_version_number, service_data_unit_identifier, quality_of_service, notification_type }
    }
}

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::service::transfer_notification::NotificationType;

    use crate::service::QualityOfService;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_notify_indication::MultiplexerAccessPointPacketNotifyIndication;
    use crate::service::test::TestParameters;
    use crate::service::test::global_multiplexer_access_point_identifier;

    #[test]
    fn holds_parameters() {
        let multiplexer_access_point_packet_notify_indication = MultiplexerAccessPointPacketNotifyIndication::<TestParameters>::new(global_multiplexer_access_point_identifier(1, 2, 3), 7, 9, QualityOfService::Expedited, NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit);

        assert_eq!(multiplexer_access_point_packet_notify_indication.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(multiplexer_access_point_packet_notify_indication.packet_version_number, 7);
        assert_eq!(multiplexer_access_point_packet_notify_indication.service_data_unit_identifier, 9);
        assert_eq!(multiplexer_access_point_packet_notify_indication.quality_of_service, QualityOfService::Expedited);
        assert_eq!(multiplexer_access_point_packet_notify_indication.notification_type, NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit);
    }
}
