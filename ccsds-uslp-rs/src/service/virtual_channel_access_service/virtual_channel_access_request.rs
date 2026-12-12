use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

/// CCSDS 732.1-B-3 - 3.6.4.2 VCA.request
pub struct VirtualChannelAccessRequest<'a, Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub service_type: ServiceType,
}

#[cfg(test)]
mod test {
    use crate::service::ServiceType;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let virtual_channel_access_request: VirtualChannelAccessRequest<'_, TestParameters> = VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&BUFFER), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), service_data_unit_identifier: 9, service_type: ServiceType::Expedited };

        assert_eq!(virtual_channel_access_request.virtual_channel_access_service_data_unit.buffer, &BUFFER);
        assert_eq!(virtual_channel_access_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(virtual_channel_access_request.service_data_unit_identifier, 9);
        assert_eq!(virtual_channel_access_request.service_type, ServiceType::Expedited);
    }
}
