use crate::service_data_unit::insert_service_data_unit::INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM;

pub use crate::service_data_unit::insert_service_data_unit::InsertServiceDataUnitError;

/// CCSDS 732.0-B-5 - 3.2.7 Insert Service Data Unit
pub struct InsertServiceDataUnit<'a> {
    buffer: &'a [u8],
}

impl<'a> InsertServiceDataUnit<'a> {
    /// CCSDS 732.0-B-5 - 3.2.7 Insert Service Data Unit
    pub fn new(buffer: &'a [u8]) -> Result<Self, InsertServiceDataUnitError> {
        if buffer.len() < INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM {
            return Err(InsertServiceDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 3.2.7 Insert Service Data Unit
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 3.2.7 Insert Service Data Unit
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::insert_service_data_unit::INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM;
    use crate::service_data_unit::insert_service_data_unit::InsertServiceDataUnitError;
    use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;

    #[test]
    fn views_octets() {
        let buffer = [0xDE, 0xAD];

        match InsertServiceDataUnit::new(&buffer) {
            Ok(insert_service_data_unit) => assert_eq!(insert_service_data_unit.buffer, &[0xDE, 0xAD]),
            Err(_) => panic!("invalid insert service data unit"),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(InsertServiceDataUnit::new(&[]), Err(InsertServiceDataUnitError::InvalidLength)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM];

        let octets = match InsertServiceDataUnit::new(&buffer) {
            Ok(insert_service_data_unit) => insert_service_data_unit.buffer(),
            Err(insert_service_data_unit_error) => panic!("invalid insert service data unit: {:?}", insert_service_data_unit_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_insert_service_data_unit() {
        let buffer = [0xFFu8; INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM];

        let octets = match InsertServiceDataUnit::new(&buffer) {
            Ok(insert_service_data_unit) => insert_service_data_unit.into_buffer(),
            Err(insert_service_data_unit_error) => panic!("invalid insert service data unit: {:?}", insert_service_data_unit_error),
        };

        assert_eq!(octets, &buffer);
    }
}
