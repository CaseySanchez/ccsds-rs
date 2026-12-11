use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::PacketQualityIndicator;
use crate::service::VerificationStatusCode;
use crate::service_data_unit::packet::packet::Packet;

/// CCSDS 732.0-B-5 - 3.3.3.3 VCP.indication
pub struct VirtualChannelPacketIndication<'a> {
    pub packet: Packet<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub packet_version_number: u8,
    pub packet_quality_indicator: Option<PacketQualityIndicator>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

#[cfg(test)]
mod test {
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_indication::VirtualChannelPacketIndication;
    use crate::service_data_unit::packet::packet::Packet;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let virtual_channel_packet_indication = VirtualChannelPacketIndication { packet: Packet::new(&buffer), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), packet_version_number: 0, packet_quality_indicator: None, verification_status_code: None };

        assert_eq!(virtual_channel_packet_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
