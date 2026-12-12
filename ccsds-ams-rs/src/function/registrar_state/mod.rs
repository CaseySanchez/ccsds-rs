pub mod registrar_state;

use core::time::Duration;

/// CCSDS 735.1-B-1 - 4.2.5 Module Registration
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredModule<Address> {
    pub module_number: u8,
    pub role_number: u8,
    pub address: Address,
    pub heartbeat_received: Duration,
}

/// CCSDS 735.1-B-1 - 4.2.3 Registrar Initialization
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotedRegistrar<Address> {
    pub unit_number: u16,
    pub address: Address,
}

/// CCSDS 735.1-B-1 - 4.2.3 Registrar Initialization
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrarStatus {
    Initializing,
    Running,
    Stopped,
}
