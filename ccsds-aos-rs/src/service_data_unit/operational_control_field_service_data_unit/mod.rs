pub mod operational_control_field_service_data_unit;
pub mod operational_control_field_service_data_unit_mut;

/// CCSDS 732.0-B-5 - 3.2.5 Operational Control Field Service Data Unit
pub const OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationalControlFieldServiceDataUnitError {
    InvalidLength,
}
