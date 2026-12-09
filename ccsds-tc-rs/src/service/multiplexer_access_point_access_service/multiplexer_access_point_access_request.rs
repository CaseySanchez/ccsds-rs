use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;
use crate::service::ServiceType;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service_data_unit::multiplexer_access_point_service_data_unit::multiplexer_access_point_service_data_unit::MultiplexerAccessPointServiceDataUnit;

/// CCSDS 232.0-B-4 - 3.5.3.2 MAPA.request
pub struct MultiplexerAccessPointAccessRequest<'a, Parameters: TcSpaceDataLinkProtocolParameters> {
    pub multiplexer_access_point_service_data_unit: MultiplexerAccessPointServiceDataUnit<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub multiplexer_access_point_identifier: u8,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub service_type: ServiceType,
}

impl<'a, Parameters: TcSpaceDataLinkProtocolParameters> MultiplexerAccessPointAccessRequest<'a, Parameters> {
    /// CCSDS 232.0-B-4 - 3.5.3.2 MAPA.request
    pub fn new(multiplexer_access_point_service_data_unit: MultiplexerAccessPointServiceDataUnit<'a>, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, multiplexer_access_point_identifier: u8, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier, service_type: ServiceType) -> Result<Self, ServiceError> {
        if multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(ServiceError::InvalidMultiplexerAccessPointIdentifier);
        }

        Ok(Self { multiplexer_access_point_service_data_unit, global_virtual_channel_identifier, multiplexer_access_point_identifier, service_data_unit_identifier, service_type })
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceError;
    use crate::service::ServiceType;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::multiplexer_access_point_service_data_unit::multiplexer_access_point_service_data_unit::MultiplexerAccessPointServiceDataUnit;

    #[test]
    fn validates_multiplexer_access_point_identifier() {
        let buffer = [0xAB, 0xCD];

        match MultiplexerAccessPointAccessRequest::<TestParameters>::new(MultiplexerAccessPointServiceDataUnit::new(&buffer), global_virtual_channel_identifier(1, 2), 3, 7, ServiceType::Expedited) {
            Ok(multiplexer_access_point_access_request) => assert_eq!(multiplexer_access_point_access_request.multiplexer_access_point_identifier, 3),
            Err(_) => panic!("invalid multiplexer access point access request"),
        }

        assert!(matches!(MultiplexerAccessPointAccessRequest::<TestParameters>::new(MultiplexerAccessPointServiceDataUnit::new(&buffer), global_virtual_channel_identifier(1, 2), 64, 7, ServiceType::Expedited), Err(ServiceError::InvalidMultiplexerAccessPointIdentifier)));
    }
}
