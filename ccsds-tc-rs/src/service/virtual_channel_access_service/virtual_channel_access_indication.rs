use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::VerificationStatusCode;
use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

/// CCSDS 232.0-B-4 - 3.6.3.4 VCA.indication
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

    #[test]
    fn holds_parameters() {
        let buffer = [0xAB, 0xCD];

        let virtual_channel_access_indication: VirtualChannelAccessIndication<'_> = VirtualChannelAccessIndication { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&buffer), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), service_type: Some(ServiceType::Expedited), verification_status_code: None };

        assert_eq!(virtual_channel_access_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
