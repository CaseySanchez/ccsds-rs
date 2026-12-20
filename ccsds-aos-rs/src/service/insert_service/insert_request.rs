use crate::service::ServiceError;
use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;

/// CCSDS 732.0-B-5 - 3.9.3.2 INSERT.request
pub struct InsertRequest<'a, InsertServiceDataUnitBuffer> {
    pub insert_service_data_unit: InsertServiceDataUnitBuffer,
    pub physical_channel_name: &'a str,
}

impl<'a, InsertServiceDataUnitBuffer: AsRef<[u8]>> InsertRequest<'a, InsertServiceDataUnitBuffer> {
    /// CCSDS 732.0-B-5 - 3.9.3.2 INSERT.request
    pub fn new(insert_service_data_unit: InsertServiceDataUnitBuffer, physical_channel_name: &'a str) -> Result<Self, ServiceError> {
        if let Err(insert_service_data_unit_error) = InsertServiceDataUnit::new(insert_service_data_unit.as_ref()) {
            return Err(ServiceError::InsertServiceDataUnitError(insert_service_data_unit_error));
        }

        Ok(Self { insert_service_data_unit, physical_channel_name })
    }
}

#[cfg(test)]
mod test {
    use crate::service::ServiceError;
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service_data_unit::insert_service_data_unit::InsertServiceDataUnitError;

    #[test]
    fn validates_insert_service_data_unit() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        match InsertRequest::new(&buffer, "physical channel") {
            Ok(insert_request) => {
                assert_eq!(insert_request.insert_service_data_unit, &buffer);
                assert_eq!(insert_request.physical_channel_name, "physical channel");
            },
            Err(service_error) => panic!("{service_error:?}"),
        }

        assert!(matches!(InsertRequest::new(&[], "physical channel"), Err(ServiceError::InsertServiceDataUnitError(InsertServiceDataUnitError::InvalidLength))));
    }
}
