pub mod operational_control_field_service_data_unit;
pub mod operational_control_field_service_data_unit_mut;

/// CCSDS 732.1-B-3 - 3.2.6 Operational Control Field Service Data Unit
pub const OPERATIONAL_CONTROL_FIELD_SERVICE_DATA_UNIT_LENGTH: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationalControlFieldServiceDataUnitError {
    InvalidLength,
}
