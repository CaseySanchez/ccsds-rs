use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 732.0-B-5 - 3.3.3.2 VCP.request
pub struct VirtualChannelPacketRequest<PacketBuffer> {
    pub packet: PacketBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub packet_version_number: u8,
}

impl<PacketBuffer: AsRef<[u8]>> VirtualChannelPacketRequest<PacketBuffer> {
    /// CCSDS 732.0-B-5 - 3.3.3.2 VCP.request
    pub fn new(packet: PacketBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, packet_version_number: u8) -> Self {
        Self { packet, global_virtual_channel_identifier, packet_version_number }
    }
}

#[cfg(test)]
mod test {
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let virtual_channel_packet_request = VirtualChannelPacketRequest::new(&buffer, global_virtual_channel_identifier(1, 2), 0);

        assert_eq!(virtual_channel_packet_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
