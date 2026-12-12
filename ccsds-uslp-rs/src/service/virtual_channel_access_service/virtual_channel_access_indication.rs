use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::VerificationStatusCode;
use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

/// CCSDS 732.1-B-3 - 3.6.4.4 VCA.indication
pub struct VirtualChannelAccessIndication<'a> {
    pub virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub service_type: Option<ServiceType>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

#[cfg(test)]
mod test {
    use crate::service::ServiceType;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let virtual_channel_access_indication = VirtualChannelAccessIndication { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&BUFFER), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), service_type: Some(ServiceType::SequenceControlled), verification_status_code: None };

        assert_eq!(virtual_channel_access_indication.virtual_channel_access_service_data_unit.buffer, &BUFFER);
        assert_eq!(virtual_channel_access_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(virtual_channel_access_indication.service_type, Some(ServiceType::SequenceControlled));
        assert_eq!(virtual_channel_access_indication.verification_status_code, None);
    }
}
