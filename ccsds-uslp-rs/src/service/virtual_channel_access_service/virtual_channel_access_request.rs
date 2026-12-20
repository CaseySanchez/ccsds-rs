use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;

/// CCSDS 732.1-B-3 - 3.6.4.2 VCA.request
pub struct VirtualChannelAccessRequest<VirtualChannelAccessServiceDataUnitBuffer, Parameters: UslpSpaceDataLinkProtocolParameters> {
    pub virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier,
    pub service_type: ServiceType,
}

impl<VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>, Parameters: UslpSpaceDataLinkProtocolParameters> VirtualChannelAccessRequest<VirtualChannelAccessServiceDataUnitBuffer, Parameters> {
    /// CCSDS 732.1-B-3 - 3.6.4.2 VCA.request
    pub fn new(virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, service_data_unit_identifier: Parameters::ServiceDataUnitIdentifier, service_type: ServiceType) -> Self {
        Self { virtual_channel_access_service_data_unit, global_virtual_channel_identifier, service_data_unit_identifier, service_type }
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceType;
    use crate::service::test::TestParameters;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let virtual_channel_access_request = VirtualChannelAccessRequest::<_, TestParameters>::new(&BUFFER, global_virtual_channel_identifier(1, 2), 9, ServiceType::Expedited);

        assert_eq!(virtual_channel_access_request.virtual_channel_access_service_data_unit, &BUFFER);
        assert_eq!(virtual_channel_access_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(virtual_channel_access_request.service_data_unit_identifier, 9);
        assert_eq!(virtual_channel_access_request.service_type, ServiceType::Expedited);
    }
}
