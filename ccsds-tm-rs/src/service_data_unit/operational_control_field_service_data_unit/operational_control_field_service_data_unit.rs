use crate::service_data_unit::operational_control_field_service_data_unit::OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH;

pub use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

/// CCSDS 132.0-B-3 - 3.2.5 Operational Control Field Service Data Unit (OCF_SDU)
pub struct OperationalControlFieldServiceDataUnit<'a> {
    buffer: &'a [u8],
}

impl<'a> OperationalControlFieldServiceDataUnit<'a> {
    /// CCSDS 132.0-B-3 - 3.2.5 Operational Control Field Service Data Unit (OCF_SDU)
    pub fn new(buffer: &'a [u8]) -> Result<Self, OperationalControlFieldServiceDataUnitError> {
        if buffer.len() != OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH {
            return Err(OperationalControlFieldServiceDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 3.2.5 Operational Control Field Service Data Unit (OCF_SDU)
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 3.2.5 Operational Control Field Service Data Unit (OCF_SDU)
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::service_data_unit::operational_control_field_service_data_unit::OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH;
    use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;
    use crate::service_data_unit::operational_control_field_service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnit;

    #[test]
    fn accepts_four_octets() {
        assert!(OperationalControlFieldServiceDataUnit::new(&[0u8; 4]).is_ok());
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(OperationalControlFieldServiceDataUnit::new(&[0u8; 3]), Err(OperationalControlFieldServiceDataUnitError::InvalidLength)));
        assert!(matches!(OperationalControlFieldServiceDataUnit::new(&[0u8; 5]), Err(OperationalControlFieldServiceDataUnitError::InvalidLength)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH];

        let octets = match OperationalControlFieldServiceDataUnit::new(&buffer) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit.buffer(),
            Err(operational_control_field_service_data_unit_error) => panic!("invalid operational control field service data unit: {:?}", operational_control_field_service_data_unit_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_operational_control_field_service_data_unit() {
        let buffer = [0x01, 0x02, 0x03, 0x04];

        let octets = match OperationalControlFieldServiceDataUnit::new(&buffer) {
            Ok(operational_control_field_service_data_unit) => operational_control_field_service_data_unit.into_buffer(),
            Err(operational_control_field_service_data_unit_error) => panic!("invalid operational control field service data unit: {:?}", operational_control_field_service_data_unit_error),
        };

        assert_eq!(octets, &[0x01, 0x02, 0x03, 0x04]);
    }
}
