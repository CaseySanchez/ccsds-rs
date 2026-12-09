use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service_data_unit::packet::packet::Packet;

/// CCSDS 232.0-B-4 - 3.3.3.2 MAPP.request
pub struct MultiplexerAccessPointPacketRequest<'a, Parameters: TcSpaceDataLinkProtocolParameters> {
    pub packet: Packet<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub multiplexer_access_point_identifier: u8,
    pub packet_version_number: u8,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub service_type: ServiceType,
}

impl<'a, Parameters: TcSpaceDataLinkProtocolParameters> MultiplexerAccessPointPacketRequest<'a, Parameters> {
    /// CCSDS 232.0-B-4 - 3.3.3.2 MAPP.request
    pub fn new(packet: Packet<'a>, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, multiplexer_access_point_identifier: u8, packet_version_number: u8, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier, service_type: ServiceType) -> Result<Self, ServiceError> {
        if multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidMultiplexerAccessPointIdentifier);
        }

        Ok(Self { packet, global_virtual_channel_identifier, multiplexer_access_point_identifier, packet_version_number, service_data_unit_identifier, service_type })
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceError;
    use crate::service::ServiceType;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::packet::packet::Packet;

    #[test]
    fn validates_multiplexer_access_point_identifier() {
        let buffer = [0xAB, 0xCD];

        match MultiplexerAccessPointPacketRequest::<TestParameters>::new(Packet::new(&buffer), global_virtual_channel_identifier(1, 2), 3, 0, 7, ServiceType::Expedited) {
            Ok(multiplexer_access_point_packet_request) => assert_eq!(multiplexer_access_point_packet_request.multiplexer_access_point_identifier, 3),
            Err(_) => panic!("invalid multiplexer access point packet request"),
        }

        assert!(matches!(MultiplexerAccessPointPacketRequest::<TestParameters>::new(Packet::new(&buffer), global_virtual_channel_identifier(1, 2), 64, 0, 7, ServiceType::Expedited), Err(ServiceError::InvalidMultiplexerAccessPointIdentifier)));
    }
}
