use crate::service::GlobalMultiplexerAccessPointIdentifier;
use crate::service::PacketQualityIndicator;
use crate::service::QualityOfService;
use crate::service::VerificationStatusCode;

/// CCSDS 732.1-B-3 - 3.3.3.4 MAPP.indication
pub struct MultiplexerAccessPointPacketIndication<PacketBuffer> {
    pub packet: PacketBuffer,
    pub global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier,
    pub packet_version_number: u8,
    pub quality_of_service: Option<QualityOfService>,
    pub packet_quality_indicator: Option<PacketQualityIndicator>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

impl<PacketBuffer: AsRef<[u8]>> MultiplexerAccessPointPacketIndication<PacketBuffer> {
    /// CCSDS 732.1-B-3 - 3.3.3.4 MAPP.indication
    pub fn new(packet: PacketBuffer, global_multiplexer_access_point_identifier: GlobalMultiplexerAccessPointIdentifier, packet_version_number: u8, quality_of_service: Option<QualityOfService>, packet_quality_indicator: Option<PacketQualityIndicator>, verification_status_code: Option<VerificationStatusCode>) -> Self {
        Self { packet, global_multiplexer_access_point_identifier, packet_version_number, quality_of_service, packet_quality_indicator, verification_status_code }
    }
}

#[cfg(test)]
mod test {
    use crate::service::PacketQualityIndicator;
    use crate::service::QualityOfService;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_indication::MultiplexerAccessPointPacketIndication;
    use crate::service::test::global_multiplexer_access_point_identifier;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let multiplexer_access_point_packet_indication = MultiplexerAccessPointPacketIndication::new(&BUFFER, global_multiplexer_access_point_identifier(1, 2, 3), 7, Some(QualityOfService::SequenceControlled), Some(PacketQualityIndicator::Complete), None);

        assert_eq!(multiplexer_access_point_packet_indication.packet, &BUFFER);
        assert_eq!(multiplexer_access_point_packet_indication.global_multiplexer_access_point_identifier, global_multiplexer_access_point_identifier(1, 2, 3));
        assert_eq!(multiplexer_access_point_packet_indication.packet_version_number, 7);
        assert_eq!(multiplexer_access_point_packet_indication.quality_of_service, Some(QualityOfService::SequenceControlled));
        assert_eq!(multiplexer_access_point_packet_indication.packet_quality_indicator, Some(PacketQualityIndicator::Complete));
        assert_eq!(multiplexer_access_point_packet_indication.verification_status_code, None);
    }
}
