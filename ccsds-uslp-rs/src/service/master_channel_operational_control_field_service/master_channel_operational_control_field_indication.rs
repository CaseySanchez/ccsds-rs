use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceError;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

/// CCSDS 732.1-B-3 - 3.8.3.3 USLP_MC_OCF.indication
pub struct MasterChannelOperationalControlFieldIndication<OperationalControlFieldServiceDataUnitBuffer> {
    pub operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnitBuffer,
    pub global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    pub operational_control_field_service_data_unit_loss_flag: Option<bool>,
}

impl<OperationalControlFieldServiceDataUnitBuffer: AsRef<[u8]>> MasterChannelOperationalControlFieldIndication<OperationalControlFieldServiceDataUnitBuffer> {
    /// CCSDS 732.1-B-3 - 3.8.3.3 USLP_MC_OCF.indication
    pub fn new(operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnitBuffer, global_virtual_channel_identifier: GlobalVirtualChannelIdentifier, operational_control_field_service_data_unit_loss_flag: Option<bool>) -> Result<Self, ServiceError> {
        if let Err(operational_control_field_service_data_unit_error) = OperationalControlFieldServiceDataUnit::new(operational_control_field_service_data_unit.as_ref()) {
            return Err(ServiceError::OperationalControlFieldServiceDataUnitError(operational_control_field_service_data_unit_error));
        }

        Ok(Self { operational_control_field_service_data_unit, global_virtual_channel_identifier, operational_control_field_service_data_unit_loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceError;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_indication::MasterChannelOperationalControlFieldIndication;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

    #[test]
    fn validates_operational_control_field_service_data_unit() {
        let buffer = [0x01, 0x02, 0x03, 0x04];

        match MasterChannelOperationalControlFieldIndication::new(&buffer, global_virtual_channel_identifier(1, 2), Some(false)) {
            Ok(master_channel_operational_control_field_indication) => {
                assert_eq!(master_channel_operational_control_field_indication.operational_control_field_service_data_unit, &buffer);
                assert_eq!(master_channel_operational_control_field_indication.global_virtual_channel_identifier, global_virtual_channel_identifier(1, 2));
                assert_eq!(master_channel_operational_control_field_indication.operational_control_field_service_data_unit_loss_flag, Some(false));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        assert!(matches!(MasterChannelOperationalControlFieldIndication::new(&[], global_virtual_channel_identifier(1, 2), Some(false)), Err(ServiceError::OperationalControlFieldServiceDataUnitError(OperationalControlFieldServiceDataUnitError::InvalidLength))));
    }
}
