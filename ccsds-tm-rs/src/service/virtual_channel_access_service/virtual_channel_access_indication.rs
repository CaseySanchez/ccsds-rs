use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::VerificationStatusCode;
use crate::service::VirtualChannelAccessStatusFields;

/// CCSDS 132.0-B-3 - 3.4.3.3 VCA.indication
pub struct VirtualChannelAccessIndication<VirtualChannelAccessServiceDataUnitBuffer> {
    pub virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer,
    pub virtual_channel_access_status_fields: VirtualChannelAccessStatusFields,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub virtual_channel_access_service_data_unit_loss_flag: Option<bool>,
    pub verification_status_code: Option<VerificationStatusCode>,
}

impl<VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>> VirtualChannelAccessIndication<VirtualChannelAccessServiceDataUnitBuffer> {
    /// CCSDS 132.0-B-3 - 3.4.3.3 VCA.indication
    pub fn new(virtual_channel_access_service_data_unit: VirtualChannelAccessServiceDataUnitBuffer, virtual_channel_access_status_fields: VirtualChannelAccessStatusFields, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, virtual_channel_access_service_data_unit_loss_flag: Option<bool>, verification_status_code: Option<VerificationStatusCode>) -> Self {
        Self { virtual_channel_access_service_data_unit, virtual_channel_access_status_fields, global_virtual_channel_identifier, virtual_channel_access_service_data_unit_loss_flag, verification_status_code }
    }
}

#[cfg(test)]
mod test {
    use crate::service::VirtualChannelAccessStatusFields;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_indication::VirtualChannelAccessIndication;

    #[test]
    fn holds_parameters() {
        let buffer = [0xAB, 0xCD];

        let virtual_channel_access_indication = VirtualChannelAccessIndication::new(&buffer, VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 0, first_header_pointer: 0 }, global_virtual_channel_identifier(1, 2), None, None);

        assert_eq!(virtual_channel_access_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
