use crate::service::GlobalVirtualChannelIdentifier;

/// CCSDS 732.0-B-5 - 3.5.3.2 VCA.request
pub struct VirtualChannelAccessRequest<VirtualChannelAccessServiceDataUnitBuffer> {
    pub virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

impl<VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>> VirtualChannelAccessRequest<VirtualChannelAccessServiceDataUnitBuffer> {
    /// CCSDS 732.0-B-5 - 3.5.3.2 VCA.request
    pub fn new(virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier) -> Self {
        Self { virtual_channel_access_service_data_unit, global_virtual_channel_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let virtual_channel_access_request = VirtualChannelAccessRequest::new(&buffer, global_virtual_channel_identifier(1, 2));

        assert_eq!(virtual_channel_access_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
