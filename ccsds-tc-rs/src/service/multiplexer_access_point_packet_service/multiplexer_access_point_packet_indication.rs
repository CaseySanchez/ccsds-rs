use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::PacketQualityIndicator;
use crate::service::ServiceError;
use crate::service::ServiceType;
use crate::service::VerificationStatusCode;
use crate::service_data_unit::packet::packet::Packet;

/// CCSDS 232.0-B-4 - 3.3.3.4 MAPP.indication
pub struct MultiplexerAccessPointPacketIndication<'a> {
    pub packet: Packet<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub multiplexer_access_point_identifier: u8,
    pub packet_version_number: u8,
    pub service_type: Option<ServiceType>,
    pub packet_quality_indicator: Option<PacketQualityIndicator>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

impl<'a> MultiplexerAccessPointPacketIndication<'a> {
    /// CCSDS 232.0-B-4 - 3.3.3.4 MAPP.indication
    pub fn new(packet: Packet<'a>, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, multiplexer_access_point_identifier: u8, packet_version_number: u8, service_type: Option<ServiceType>, packet_quality_indicator: Option<PacketQualityIndicator>, verification_status_code: Option<VerificationStatusCode>) -> Result<Self, ServiceError> {
        if multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidMultiplexerAccessPointIdentifier);
        }

        Ok(Self { packet, global_virtual_channel_identifier, multiplexer_access_point_identifier, packet_version_number, service_type, packet_quality_indicator, verification_status_code })
    }
}

#[cfg(test)]
mod test {
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceError;
    use crate::service::ServiceType;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_indication::MultiplexerAccessPointPacketIndication;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::packet::packet::Packet;

    #[test]
    fn validates_multiplexer_access_point_identifier() {
        let buffer = [0xAB, 0xCD];

        match MultiplexerAccessPointPacketIndication::new(Packet::new(&buffer), global_virtual_channel_identifier(1, 2), 3, 0, Some(ServiceType::Expedited), Some(PacketQualityIndicator::Complete), None) {
            Ok(multiplexer_access_point_packet_indication) => assert_eq!(multiplexer_access_point_packet_indication.multiplexer_access_point_identifier, 3),
            Err(_) => panic!("invalid multiplexer access point packet indication"),
        }

        assert!(matches!(MultiplexerAccessPointPacketIndication::new(Packet::new(&buffer), global_virtual_channel_identifier(1, 2), 64, 0, Some(ServiceType::Expedited), Some(PacketQualityIndicator::Complete), None), Err(ServiceError::InvalidMultiplexerAccessPointIdentifier)));
    }
}
