use crate::service_data_unit::operational_control_field_service_data_unit::OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH;

pub use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

/// CCSDS 732.0-B-5 - 3.2.5 Operational Control Field Service Data Unit
pub struct OperationalControlFieldServiceDataUnitMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> OperationalControlFieldServiceDataUnitMut<'a> {
    /// CCSDS 732.0-B-5 - 3.2.5 Operational Control Field Service Data Unit
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, OperationalControlFieldServiceDataUnitError> {
        if buffer.len() != OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH {
            return Err(OperationalControlFieldServiceDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 3.2.5 Operational Control Field Service Data Unit
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 3.2.5 Operational Control Field Service Data Unit
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 3.2.5 Operational Control Field Service Data Unit
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::operational_control_field_service_data_unit::OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH;
    use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit_mut::OperationalControlFieldServiceDataUnitMut;

    #[test]
    fn accepts_four_octets() {
        assert!(OperationalControlFieldServiceDataUnitMut::new(&mut [0u8; 4]).is_ok());
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(OperationalControlFieldServiceDataUnitMut::new(&mut [0u8; 3]), Err(OperationalControlFieldServiceDataUnitError::InvalidLength)));
        assert!(matches!(OperationalControlFieldServiceDataUnitMut::new(&mut [0u8; 5]), Err(OperationalControlFieldServiceDataUnitError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH];

        let mut operational_control_field_service_data_unit = match OperationalControlFieldServiceDataUnitMut::new(&mut buffer) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit,
            Err(operational_control_field_service_data_unit_error) => panic!("invalid operational control field service data unit: {:?}", operational_control_field_service_data_unit_error),
        };

        assert_eq!(operational_control_field_service_data_unit.buffer(), &[0u8; OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH]);

        operational_control_field_service_data_unit.buffer_mut().fill(0xFF);

        assert_eq!(operational_control_field_service_data_unit.buffer(), &[0xFF; OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH]);
        assert_eq!(buffer, [0xFF; OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_operational_control_field_service_data_unit_mut() {
        let mut buffer = [0u8; OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH];

        let octets = match OperationalControlFieldServiceDataUnitMut::new(&mut buffer) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit.into_buffer_mut(),
            Err(operational_control_field_service_data_unit_error) => panic!("invalid operational control field service data unit: {:?}", operational_control_field_service_data_unit_error),
        };

        octets.copy_from_slice(&[0xFF; OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH]);

        assert_eq!(buffer, [0xFF; OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH]);
    }
}
