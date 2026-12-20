use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::PacketQualityIndicator;
use crate::service::ServiceType;
use crate::service::VerificationStatusCode;

/// CCSDS 232.0-B-4 - 3.4.3.4 VCP.indication
pub struct VirtualChannelPacketIndication<PacketBuffer> {
    pub packet: PacketBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub packet_version_number: u8,
    pub service_type: Option<ServiceType>,
    pub packet_quality_indicator: Option<PacketQualityIndicator>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

impl<PacketBuffer: AsRef<[u8]>> VirtualChannelPacketIndication<PacketBuffer> {
    /// CCSDS 232.0-B-4 - 3.4.3.4 VCP.indication
    pub fn new(packet: PacketBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, packet_version_number: u8, service_type: Option<ServiceType>, packet_quality_indicator: Option<PacketQualityIndicator>, verification_status_code: Option<VerificationStatusCode>) -> Self {
        Self { packet, global_virtual_channel_identifier, packet_version_number, service_type, packet_quality_indicator, verification_status_code }
    }
}

#[cfg(test)]
mod test {
    use crate::service::PacketQualityIndicator;
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;

    #[test]
    fn holds_parameters() {
        let buffer = [0xAB, 0xCD];

        let virtual_channel_packet_indication = VirtualChannelPacketIndication::new(&buffer, global_virtual_channel_identifier(1, 2), 0, Some(ServiceType::Expedited), Some(PacketQualityIndicator::Complete), None);

        assert_eq!(virtual_channel_packet_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
