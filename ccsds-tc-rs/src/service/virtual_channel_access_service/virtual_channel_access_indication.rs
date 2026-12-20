use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::VerificationStatusCode;

/// CCSDS 232.0-B-4 - 3.6.3.4 VCA.indication
pub struct VirtualChannelAccessIndication<VirtualChannelAccessServiceDataUnitBuffer> {
    pub virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub service_type: Option<ServiceType>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

impl<VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>> VirtualChannelAccessIndication<VirtualChannelAccessServiceDataUnitBuffer> {
    /// CCSDS 232.0-B-4 - 3.6.3.4 VCA.indication
    pub fn new(virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, service_type: Option<ServiceType>, verification_status_code: Option<VerificationStatusCode>) -> Self {
        Self { virtual_channel_access_service_data_unit, global_virtual_channel_identifier, service_type, verification_status_code }
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;

    #[test]
    fn holds_parameters() {
        let buffer = [0xAB, 0xCD];

        let virtual_channel_access_indication = VirtualChannelAccessIndication::new(&buffer, global_virtual_channel_identifier(1, 2), Some(ServiceType::Expedited), None);

        assert_eq!(virtual_channel_access_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
