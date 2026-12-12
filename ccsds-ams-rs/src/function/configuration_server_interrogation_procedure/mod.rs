pub mod configuration_server_interrogation_procedure;

use core::time::Duration;

/// CCSDS 735.1-B-1 - 4.2.2 Configuration Server Interrogation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interrogation {
    pub location_index: usize,
    pub deadline: Duration,
    pub query_number: u32,
}
