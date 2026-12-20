use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;

/// CCSDS 732.1-B-3 - 3.4.3.2 VCP.request
pub struct VirtualChannelPacketRequest<PacketBuffer, Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub packet: PacketBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub packet_version_number: u8,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub service_type: ServiceType,
}

impl<PacketBuffer: AsRef<[u8]>, Parameters: UslpSpaceDataLinkProtocolParameters> VirtualChannelPacketRequest<PacketBuffer, Parameters> {
    /// CCSDS 732.1-B-3 - 3.4.3.2 VCP.request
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

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let virtual_channel_packet_request = VirtualChannelPacketRequest::<_, TestParameters>::new(&BUFFER, global_virtual_channel_identifier(1, 2), 7, 9, ServiceType::Expedited);

        assert_eq!(virtual_channel_packet_request.packet, &BUFFER);
        assert_eq!(virtual_channel_packet_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(virtual_channel_packet_request.packet_version_number, 7);
        assert_eq!(virtual_channel_packet_request.service_data_unit_identifier, 9);
        assert_eq!(virtual_channel_packet_request.service_type, ServiceType::Expedited);
    }
}
