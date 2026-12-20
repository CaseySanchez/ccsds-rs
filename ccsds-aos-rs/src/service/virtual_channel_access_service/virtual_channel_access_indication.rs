use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::VerificationStatusCode;

/// CCSDS 732.0-B-5 - 3.5.3.3 VCA.indication
pub struct VirtualChannelAccessIndication<VirtualChannelAccessServiceDataUnitBuffer> {
    pub virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub virtual_channel_access_service_data_unit_loss_flag: Option<bool>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

impl<VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>> VirtualChannelAccessIndication<VirtualChannelAccessServiceDataUnitBuffer> {
    /// CCSDS 732.0-B-5 - 3.5.3.3 VCA.indication
    pub fn new(virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, virtual_channel_access_service_data_unit_loss_flag: Option<bool>, verification_status_code: Option<VerificationStatusCode>) -> Self {
        Self { virtual_channel_access_service_data_unit, global_virtual_channel_identifier, virtual_channel_access_service_data_unit_loss_flag, verification_status_code }
    }
}

#[cfg(test)]
mod test {
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let virtual_channel_access_indication = VirtualChannelAccessIndication::new(&buffer, global_virtual_channel_identifier(1, 2), None, None);

        assert_eq!(virtual_channel_access_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
