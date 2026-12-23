use crate::service_data_unit::insert_service_data_unit::INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM;

pub use crate::service_data_unit::insert_service_data_unit::InsertServiceDataUnitError;

/// CCSDS 732.0-B-5 - 3.2.7 Insert Service Data Unit
pub struct InsertServiceDataUnitMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> InsertServiceDataUnitMut<'a> {
    /// CCSDS 732.0-B-5 - 3.2.7 Insert Service Data Unit
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, InsertServiceDataUnitError> {
        if buffer.len() < INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM {
            return Err(InsertServiceDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 3.2.7 Insert Service Data Unit
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 3.2.7 Insert Service Data Unit
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 3.2.7 Insert Service Data Unit
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::insert_service_data_unit::INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM;
    use crate::service_data_unit::insert_service_data_unit::InsertServiceDataUnitError;
    use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit_mut::InsertServiceDataUnitMut;

    #[test]
    fn views_octets() {
        let mut buffer = [0xDE, 0xAD];

        match InsertServiceDataUnitMut::new(&mut buffer) {
            Ok(insert_service_data_unit) => assert_eq!(insert_service_data_unit.buffer, &[0xDE, 0xAD]),
            Err(_) => panic!("invalid insert service data unit"),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(InsertServiceDataUnitMut::new(&mut []), Err(InsertServiceDataUnitError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM];

        let mut insert_service_data_unit = match InsertServiceDataUnitMut::new(&mut buffer) {
            Ok(insert_service_data_unit) => insert_service_data_unit,
            Err(insert_service_data_unit_error) => panic!("invalid insert service data unit: {:?}", insert_service_data_unit_error),
        };

        assert_eq!(insert_service_data_unit.buffer(), &[0u8; INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM]);

        insert_service_data_unit.buffer_mut().fill(0xFF);

        assert_eq!(insert_service_data_unit.buffer(), &[0xFF; INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM]);
        assert_eq!(buffer, [0xFF; INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM]);
    }

    #[test]
    fn into_buffer_mut_outlives_insert_service_data_unit_mut() {
        let mut buffer = [0u8; INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM];

        let octets = match InsertServiceDataUnitMut::new(&mut buffer) {
            Ok(insert_service_data_unit) => insert_service_data_unit.into_buffer_mut(),
            Err(insert_service_data_unit_error) => panic!("invalid insert service data unit: {:?}", insert_service_data_unit_error),
        };

        octets.copy_from_slice(&[0xFF; INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM]);

        assert_eq!(buffer, [0xFF; INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM]);
    }
}
