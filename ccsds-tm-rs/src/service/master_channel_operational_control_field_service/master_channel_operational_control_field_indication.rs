use crate::service::MasterChannelIdentifier;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

/// CCSDS 132.0-B-3 - 3.9.3.3 MC_OCF.indication
pub struct MasterChannelOperationalControlFieldIndication<'a> {
    pub operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnit<'a>,
    pub master_channel_identifier: MasterChannelIdentifier,
    pub operational_control_field_service_data_unit_loss_flag: Option<bool>,
}

#[cfg(test)]
mod test {
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_indication::MasterChannelOperationalControlFieldIndication;
    use crate::service::test::master_channel_identifier;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

    #[test]
    fn holds_parameters() {
        let buffer = [0u8; 4];
        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(&buffer) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(_) => panic!("invalid operational control field service data unit"),
        };

        let master_channel_operational_control_field_indication = MasterChannelOperationalControlFieldIndication { operational_control_field_service_data_unit, master_channel_identifier: master_channel_identifier(1), operational_control_field_service_data_unit_loss_flag: None };

        assert_eq!(master_channel_operational_control_field_indication.master_channel_identifier, master_channel_identifier(1));
    }
}
