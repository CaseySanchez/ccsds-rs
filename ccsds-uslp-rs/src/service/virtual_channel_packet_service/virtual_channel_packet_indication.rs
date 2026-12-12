use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::PacketQualityIndicator;
use crate::service::ServiceType;
use crate::service::VerificationStatusCode;
use crate::service_data_unit::packet::packet::Packet;

/// CCSDS 732.1-B-3 - 3.4.3.4 VCP.indication
pub struct VirtualChannelPacketIndication<'a> {
    pub packet: Packet<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub packet_version_number: u8,
    pub service_type: Option<ServiceType>,
    pub packet_quality_indicator: Option<PacketQualityIndicator>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

#[cfg(test)]
mod test {
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
    use crate::service_data_unit::packet::packet::Packet;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let virtual_channel_packet_indication = VirtualChannelPacketIndication { packet: Packet::new(&BUFFER), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), packet_version_number: 7, service_type: Some(ServiceType::SequenceControlled), packet_quality_indicator: Some(PacketQualityIndicator::Complete), verification_status_code: None };

        assert_eq!(virtual_channel_packet_indication.packet.buffer, &BUFFER);
        assert_eq!(virtual_channel_packet_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(virtual_channel_packet_indication.packet_version_number, 7);
        assert_eq!(virtual_channel_packet_indication.service_type, Some(ServiceType::SequenceControlled));
        assert_eq!(virtual_channel_packet_indication.packet_quality_indicator, Some(PacketQualityIndicator::Complete));
        assert_eq!(virtual_channel_packet_indication.verification_status_code, None);
    }
}
