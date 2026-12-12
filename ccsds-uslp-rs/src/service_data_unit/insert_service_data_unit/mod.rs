pub mod insert_service_data_unit;
pub mod insert_service_data_unit_mut;

/// CCSDS 732.1-B-3 - 3.2.8 Insert Service Data Unit
pub const INSERT_SERVICE_DATA_UNIT_LENGTH_MINIMUM: usize = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertServiceDataUnitError {
    InvalidLength,
}
