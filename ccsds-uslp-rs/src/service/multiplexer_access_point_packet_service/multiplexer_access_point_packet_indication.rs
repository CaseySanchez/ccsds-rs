use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::PacketQualityIndicator;
use crate::service::QualityOfService;
use crate::service::VerificationStatusCode;
use crate::service_data_unit::packet::packet::Packet;

/// CCSDS 732.1-B-3 - 3.3.3.4 MAPP.indication
pub struct MultiplexerAccessPointPacketIndication<'a> {
    pub packet: Packet<'a>,
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub packet_version_number: u8,
    pub quality_of_service: Option<QualityOfService>,
    pub packet_quality_indicator: Option<PacketQualityIndicator>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

#[cfg(test)]
mod test {
    use crate::service::PacketQualityIndicator;
    use crate::service::QualityOfService;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_indication::MultiplexerAccessPointPacketIndication;
    use crate::service::test::global_multiplexer_access_point_identifier;
    use crate::service_data_unit::packet::packet::Packet;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let multiplexer_access_point_packet_indication = MultiplexerAccessPointPacketIndication { packet: Packet::new(&BUFFER), global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(1, 2, 3), packet_version_number: 7, quality_of_service: Some(QualityOfService::SequenceControlled), packet_quality_indicator: Some(PacketQualityIndicator::Complete), verification_status_code: None };

        assert_eq!(multiplexer_access_point_packet_indication.packet.buffer, &BUFFER);
        assert_eq!(multiplexer_access_point_packet_indication.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(multiplexer_access_point_packet_indication.packet_version_number, 7);
        assert_eq!(multiplexer_access_point_packet_indication.quality_of_service, Some(QualityOfService::SequenceControlled));
        assert_eq!(multiplexer_access_point_packet_indication.packet_quality_indicator, Some(PacketQualityIndicator::Complete));
        assert_eq!(multiplexer_access_point_packet_indication.verification_status_code, None);
    }
}
