use crate::service_data_unit::operational_control_field_service_data_unit::OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH;

pub use crate::service_data_unit::operational_control_field_service_data_unit::OperationalControlFieldServiceDataUnitError;

/// CCSDS 132.0-B-3 - 3.2.5 Operational Control Field Service Data Unit (OCF_SDU)
pub struct OperationalControlFieldServiceDataUnit<'a> {
    pub buffer: &'a [u8],
}

impl<'a> OperationalControlFieldServiceDataUnit<'a> {
    /// CCSDS 132.0-B-3 - 3.2.5 Operational Control Field Service Data Unit (OCF_SDU)
    pub fn new(buffer: &'a [u8]) -> Result<Self, OperationalControlFieldServiceDataUnitError> {
        if buffer.len() != OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH {
            return Err(OperationalControlFieldServiceDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }
}

#[cfg(test)]
mod test {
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
}
