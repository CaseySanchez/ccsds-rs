pub mod configuration_server_state;

use core::time::Duration;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::ENDPOINT_NAME_LENGTH_MAXIMUM;

/// CCSDS 735.1-B-1 - 4.2.3 Registrar Initialization
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotedCellRegistrar<Address> {
    pub venture_number: u8,
    pub unit_number: u16,
    pub meta_ams_endpoint_name: [u8; ENDPOINT_NAME_LENGTH_MAXIMUM],
    pub meta_ams_endpoint_name_length: usize,
    pub address: Address,
    pub heartbeat_received: Duration,
}

impl<Address> NotedCellRegistrar<Address> {
    /// CCSDS 735.1-B-1 - 5.1.5.2 MAMS Endpoint Name
    pub fn meta_ams_endpoint_name(&self) -> &[u8] {
        match self.meta_ams_endpoint_name.get(..self.meta_ams_endpoint_name_length) {
            Some(meta_ams_endpoint_name) => meta_ams_endpoint_name,
            None => &[],
        }
    }
}

/// CCSDS 735.1-B-1 - 4.2.1 Configuration Server Initialization
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigurationServerStatus {
    Running,
    Stopped,
}
