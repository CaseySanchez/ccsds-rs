pub mod insert_service_data_unit;
pub mod insert_service_data_unit_mut;

/// CCSDS 732.0-B-5 - 3.2.7 Insert Service Data Unit
pub const INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM: usize = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertServiceDataUnitError {
    InvalidLength,
}
