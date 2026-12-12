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

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::service::transfer_notification::NotificationType;

    use crate::service::QualityOfService;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_notify_indication::MultiplexerAccessPointPacketNotifyIndication;
    use crate::service::test::TestParameters;
    use crate::service::test::global_multiplexer_access_point_identifier;

    #[test]
    fn holds_parameters() {
        let multiplexer_access_point_packet_notify_indication: MultiplexerAccessPointPacketNotifyIndication<TestParameters> = MultiplexerAccessPointPacketNotifyIndication { global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(1, 2, 3), packet_version_number: 7, service_data_unit_identifier: 9, quality_of_service: QualityOfService::Expedited, notification_type: NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit };

        assert_eq!(multiplexer_access_point_packet_notify_indication.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(multiplexer_access_point_packet_notify_indication.packet_version_number, 7);
        assert_eq!(multiplexer_access_point_packet_notify_indication.service_data_unit_identifier, 9);
        assert_eq!(multiplexer_access_point_packet_notify_indication.quality_of_service, QualityOfService::Expedited);
        assert_eq!(multiplexer_access_point_packet_notify_indication.notification_type, NotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit);
    }
}
