use crate::service::GlobalVirtualChannelIdentifier;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

/// CCSDS 132.0-B-3 - 3.6.3.2 VC_OCF.request
pub struct VirtualChannelOperationalControlFieldRequest<'a> {
    pub operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnit<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_request::VirtualChannelOperationalControlFieldRequest;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

    #[test]
    fn holds_parameters() {
        let buffer = [0u8; 4];
        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(&buffer) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(_) => panic!("invalid operational control field service data unit"),
        };

        let virtual_channel_operational_control_field_request = VirtualChannelOperationalControlFieldRequest { operational_control_field_service_data_unit, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) };

        assert_eq!(virtual_channel_operational_control_field_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
