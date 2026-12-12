use crate::service_data_unit::insert_service_data_unit::INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM;

pub use crate::service_data_unit::insert_service_data_unit::InsertServiceDataUnitError;

/// CCSDS 732.1-B-3 - 3.2.8 Insert Service Data Unit
pub struct InsertServiceDataUnitMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> InsertServiceDataUnitMut<'a> {
    /// CCSDS 732.1-B-3 - 3.2.8 Insert Service Data Unit
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, InsertServiceDataUnitError> {
        if buffer.len() < INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM {
            return Err(InsertServiceDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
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
}
