use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;

/// CCSDS 232.0-B-4 - 3.4.3.2 VCP.request
pub struct VirtualChannelPacketRequest<PacketBuffer, Parameters: TcSpaceDataLinkProtocolParameters> {
    pub packet: PacketBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub packet_version_number: u8,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub service_type: ServiceType,
}

impl<PacketBuffer: AsRef<[u8]>, Parameters: TcSpaceDataLinkProtocolParameters> VirtualChannelPacketRequest<PacketBuffer, Parameters> {
    /// CCSDS 232.0-B-4 - 3.4.3.2 VCP.request
    pub fn new(packet: PacketBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, packet_version_number: u8, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier, service_type: ServiceType) -> Self {
        Self { packet, global_virtual_channel_identifier, packet_version_number, service_data_unit_identifier, service_type }
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceType;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    #[test]
    fn holds_parameters() {
        let buffer = [0xAB, 0xCD];

        let virtual_channel_packet_request = VirtualChannelPacketRequest::<_, TestParameters>::new(&buffer, global_virtual_channel_identifier(1, 2), 0, 7, ServiceType::Expedited);

        assert_eq!(virtual_channel_packet_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
