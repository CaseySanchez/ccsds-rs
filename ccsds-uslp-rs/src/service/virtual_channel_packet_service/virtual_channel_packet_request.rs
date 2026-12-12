use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service_data_unit::packet::packet::Packet;

/// CCSDS 732.1-B-3 - 3.4.3.2 VCP.request
pub struct VirtualChannelPacketRequest<'a, Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub packet: Packet<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub packet_version_number: u8,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub service_type: ServiceType,
}

#[cfg(test)]
mod test {
    use crate::service::ServiceType;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
    use crate::service_data_unit::packet::packet::Packet;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let virtual_channel_packet_request: VirtualChannelPacketRequest<'_, TestParameters> = VirtualChannelPacketRequest { packet: Packet::new(&BUFFER), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), packet_version_number: 7, service_data_unit_identifier: 9, service_type: ServiceType::Expedited };

        assert_eq!(virtual_channel_packet_request.packet.buffer, &BUFFER);
        assert_eq!(virtual_channel_packet_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(virtual_channel_packet_request.packet_version_number, 7);
        assert_eq!(virtual_channel_packet_request.service_data_unit_identifier, 9);
        assert_eq!(virtual_channel_packet_request.service_type, ServiceType::Expedited);
    }
}
