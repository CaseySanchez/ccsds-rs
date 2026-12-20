use crate::service::ServiceError;
use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;

/// CCSDS 732.1-B-3 - 3.11.3.3 INSERT.indication
pub struct InsertIndication<'a, InsertServiceDataUnitBuffer> {
    pub insert_service_data_unit: InsertServiceDataUnitBuffer,
    pub physical_channel_name: &'a str,
    pub insert_service_data_unit_loss_flag: Option<bool>,
}

impl<'a, InsertServiceDataUnitBuffer: AsRef<[u8]>> InsertIndication<'a, InsertServiceDataUnitBuffer> {
    /// CCSDS 732.1-B-3 - 3.11.3.3 INSERT.indication
    pub fn new(insert_service_data_unit: InsertServiceDataUnitBuffer, physical_channel_name: &'a str, insert_service_data_unit_loss_flag: Option<bool>) -> Result<Self, ServiceError> {
        if let Err(insert_service_data_unit_error) = InsertServiceDataUnit::new(insert_service_data_unit.as_ref()) {
            return Err(ServiceError::InsertServiceDataUnitError(insert_service_data_unit_error));
        }

        Ok(Self { insert_service_data_unit, physical_channel_name, insert_service_data_unit_loss_flag })
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceError;
    use crate::service::insert_service::insert_indication::InsertIndication;
    use crate::service_data_unit::insert_service_data_unit::InsertServiceDataUnitError;

    #[test]
    fn validates_insert_service_data_unit() {
        let buffer = [0xAB, 0xCD];

        match InsertIndication::new(&buffer, "test", Some(false)) {
            Ok(insert_indication) => {
                assert_eq!(insert_indication.insert_service_data_unit, &buffer);
                assert_eq!(insert_indication.physical_channel_name, "test");
                assert_eq!(insert_indication.insert_service_data_unit_loss_flag, Some(false));
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        assert!(matches!(InsertIndication::new(&[], "test", Some(false)), Err(ServiceError::InsertServiceDataUnitError(InsertServiceDataUnitError::InvalidLength))));
    }
}
