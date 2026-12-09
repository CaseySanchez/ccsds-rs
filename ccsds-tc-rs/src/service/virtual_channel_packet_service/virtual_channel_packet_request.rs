use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service_data_unit::packet::packet::Packet;

/// CCSDS 232.0-B-4 - 3.4.3.2 VCP.request
pub struct VirtualChannelPacketRequest<'a, Parameters: TcSpaceDataLinkProtocolParameters> {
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

    #[test]
    fn holds_parameters() {
        let buffer = [0xAB, 0xCD];

        let virtual_channel_packet_request: VirtualChannelPacketRequest<'_, TestParameters> = VirtualChannelPacketRequest { packet: Packet::new(&buffer), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), packet_version_number: 0, service_data_unit_identifier: 7, service_type: ServiceType::Expedited };

        assert_eq!(virtual_channel_packet_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
