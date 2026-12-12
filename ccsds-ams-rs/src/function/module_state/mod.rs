pub mod module_state;

use core::time::Duration;

/// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
pub const NUMBER_OF_DELIVERY_VECTORS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleStateError {
    PoolFull,
    InvalidDeliveryVectorNumber,
}

/// CCSDS 735.1-B-1 - 4.2.5 Module Registration
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotedModule<Address> {
    pub unit_number: u16,
    pub module_number: u8,
    pub role_number: u8,
    pub meta_ams_address: Option<Address>,
    pub best_fit_delivery_points: [Option<Address>; NUMBER_OF_DELIVERY_VECTORS],
}

/// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotedAssertion {
    pub asserting_unit_number: u16,
    pub asserting_module_number: u8,
    pub subject_number: i16,
    pub continuum_number: u16,
    pub unit_number: u16,
    pub role_number: u8,
    pub delivery_vector_number: u8,
    pub priority: u8,
    pub flow_label: u8,
}

/// CCSDS 735.1-B-1 - 4.3.5 Query
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingQuery {
    pub context: u32,
    pub deadline: Option<Duration>,
}
