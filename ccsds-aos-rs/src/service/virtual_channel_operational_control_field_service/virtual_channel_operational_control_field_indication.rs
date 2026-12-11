use crate::service::GlobalVirtualChannelIdentifier;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

/// CCSDS 732.0-B-5 - 3.6.3.3 VC_OCF.indication
pub struct VirtualChannelOperationalControlFieldIndication<'a> {
    pub operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnit<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub operational_control_field_service_data_unit_loss_flag: Option<bool>,
}

#[cfg(test)]
mod test {
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_indication::VirtualChannelOperationalControlFieldIndication;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(&buffer[..4]) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(_) => panic!("invalid operational control field service data unit"),
        };

        let virtual_channel_operational_control_field_indication = VirtualChannelOperationalControlFieldIndication { operational_control_field_service_data_unit, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), operational_control_field_service_data_unit_loss_flag: None };

        assert_eq!(virtual_channel_operational_control_field_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
