use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::VirtualChannelAccessStatusFields;
use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

/// CCSDS 132.0-B-3 - 3.4.3.2 VCA.request
pub struct VirtualChannelAccessRequest<'a> {
    pub virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit<'a>,
    pub virtual_channel_access_status_fields: VirtualChannelAccessStatusFields,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::service::VirtualChannelAccessStatusFields;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service_data_unit::virtual_channel_access_service_data_unit::virtual_channel_access_service_data_unit::VirtualChannelAccessServiceDataUnit;

    #[test]
    fn holds_parameters() {
        let buffer = [0xAB, 0xCD];

        let virtual_channel_access_request = VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnit::new(&buffer), virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 0, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) };

        assert_eq!(virtual_channel_access_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
