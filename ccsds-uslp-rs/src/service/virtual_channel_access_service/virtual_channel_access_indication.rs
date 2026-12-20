use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::VerificationStatusCode;

/// CCSDS 732.1-B-3 - 3.6.4.4 VCA.indication
pub struct VirtualChannelAccessIndication<VirtualChannelAccessServiceDataUnitBuffer> {
    pub virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub service_type: Option<ServiceType>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

impl<VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>> VirtualChannelAccessIndication<VirtualChannelAccessServiceDataUnitBuffer> {
    /// CCSDS 732.1-B-3 - 3.6.4.4 VCA.indication
    pub fn new(virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, service_type: Option<ServiceType>, verification_status_code: Option<VerificationStatusCode>) -> Self {
        Self { virtual_channel_access_service_data_unit, global_virtual_channel_identifier, service_type, verification_status_code }
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let virtual_channel_access_indication = VirtualChannelAccessIndication::new(&BUFFER, global_virtual_channel_identifier(1, 2), Some(ServiceType::SequenceControlled), None);

        assert_eq!(virtual_channel_access_indication.virtual_channel_access_service_data_unit, &BUFFER);
        assert_eq!(virtual_channel_access_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(virtual_channel_access_indication.service_type, Some(ServiceType::SequenceControlled));
        assert_eq!(virtual_channel_access_indication.verification_status_code, None);
    }
}
