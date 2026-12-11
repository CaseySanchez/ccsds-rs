use crate::service::MasterChannelIdentifier;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

/// CCSDS 132.0-B-3 - 3.9.3.2 MC_OCF.request
pub struct MasterChannelOperationalControlFieldRequest<'a> {
    pub operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnit<'a>,
    pub master_channel_identifier: MasterChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::test::master_channel_identifier;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

    #[test]
    fn holds_parameters() {
        let buffer = [0u8; 4];
        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(&buffer) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(_) => panic!("invalid operational control field service data unit"),
        };

        let master_channel_operational_control_field_request = MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit, master_channel_identifier: master_channel_identifier(1) };

        assert_eq!(master_channel_operational_control_field_request.master_channel_identifier, master_channel_identifier(1));
    }
}
