use crate::service::MasterChannelIdentifier;
use crate::service::ServiceError;
use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

/// CCSDS 132.0-B-3 - 3.9.3.3 MC_OCF.indication
pub struct MasterChannelOperationalControlFieldIndication<OperationalControlFieldServiceDataUnitBuffer> {
    pub operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnitBuffer,
    pub master_channel_identifier: MasterChannelIdentifier,
    pub operational_control_field_service_data_unit_loss_flag: Option<bool>,
}

impl<OperationalControlFieldServiceDataUnitBuffer: AsRef<[u8]>> MasterChannelOperationalControlFieldIndication<OperationalControlFieldServiceDataUnitBuffer> {
    /// CCSDS 132.0-B-3 - 3.9.3.3 MC_OCF.indication
    pub fn new(operational_control_field_service_data_unit: OperationalControlFieldServiceDataUnitBuffer, master_channel_identifier: MasterChannelIdentifier, operational_control_field_service_data_unit_loss_flag: Option<bool>) -> Result<Self, ServiceError> {
        if let Err(operational_control_field_service_data_unit_error) = OperationalControlFieldServiceDataUnit::new(operational_control_field_service_data_unit.as_ref()) {
            return Err(ServiceError::OperationalControlFieldServiceDataUnitError(operational_control_field_service_data_unit_error));
        }

        Ok(Self { operational_control_field_service_data_unit, master_channel_identifier, operational_control_field_service_data_unit_loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceError;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_indication::MasterChannelOperationalControlFieldIndication;
    use crate::service::test::master_channel_identifier;
    use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

    #[test]
    fn validates_operational_control_field_service_data_unit() {
        let buffer = [0u8; 4];

        match MasterChannelOperationalControlFieldIndication::new(&buffer, master_channel_identifier(1), None) {
            Ok(master_channel_operational_control_field_indication) => {
                assert_eq!(master_channel_operational_control_field_indication.operational_control_field_service_data_unit, &buffer);
                assert_eq!(master_channel_operational_control_field_indication.master_channel_identifier, master_channel_identifier(1));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        assert!(matches!(MasterChannelOperationalControlFieldIndication::new(&[], master_channel_identifier(1), None), Err(ServiceError::OperationalControlFieldServiceDataUnitError(OperationalControlFieldServiceDataUnitError::InvalidLength))));
    }
}
