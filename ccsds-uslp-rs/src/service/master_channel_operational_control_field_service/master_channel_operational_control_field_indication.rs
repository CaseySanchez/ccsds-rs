use crate::service::GlobalVirtualChannelIdentifier;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

/// CCSDS 732.1-B-3 - 3.8.3.3 USLP_MC_OCF.indication
pub struct MasterChannelOperationalControlFieldIndication<'a> {
    pub operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnit<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub operational_control_field_service_data_unit_loss_flag: Option<bool>,
}

#[cfg(test)]
mod test {
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_indication::MasterChannelOperationalControlFieldIndication;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

    const OPERATIONAL_CONTROL_FIELD: [u8; 4] = [0x01, 0x02, 0x03, 0x04];

    #[test]
    fn holds_parameters() {
        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(&OPERATIONAL_CONTROL_FIELD) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(error) => panic!("{error:?}"),
        };

        let master_channel_operational_control_field_indication = MasterChannelOperationalControlFieldIndication { operational_control_field_service_data_unit, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), operational_control_field_service_data_unit_loss_flag: Some(false) };

        assert_eq!(master_channel_operational_control_field_indication.operational_control_field_service_data_unit.buffer, &OPERATIONAL_CONTROL_FIELD);
        assert_eq!(master_channel_operational_control_field_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
        assert_eq!(master_channel_operational_control_field_indication.operational_control_field_service_data_unit_loss_flag, Some(false));
    }
}
