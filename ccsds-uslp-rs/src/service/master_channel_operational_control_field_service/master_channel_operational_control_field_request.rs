use crate::service::GlobalVirtualChannelIdentifier;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

/// CCSDS 732.1-B-3 - 3.8.3.2 USLP_MC_OCF.request
pub struct MasterChannelOperationalControlFieldRequest<'a> {
    pub operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnit<'a>,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
}

#[cfg(test)]
mod test {
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

    const OPERATIONAL_CONTROL_FIELD: [u8; 4] = [0x01, 0x02, 0x03, 0x04];

    #[test]
    fn holds_parameters() {
        let operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnit::new(&OPERATIONAL_CONTROL_FIELD) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(error) => panic!("{error:?}"),
        };

        let master_channel_operational_control_field_request = MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) };

        assert_eq!(master_channel_operational_control_field_request.operational_control_field_service_data_unit.buffer, &OPERATIONAL_CONTROL_FIELD);
        assert_eq!(master_channel_operational_control_field_request.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
    }
}
