use crate::service::GlobalVirtualChannelIdentifier;
use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

/// CCSDS 732.0-B-5 - 3.5.3.2 VCA.request
pub struct VirtualChannelAccessRequest<'a> {
    pub virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let virtual_channel_access_request = VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&buffer), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) };

        assert_eq!(virtual_channel_access_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
