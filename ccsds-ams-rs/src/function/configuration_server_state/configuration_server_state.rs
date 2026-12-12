pub use crate::function::configuration_server_state::ConfigurationServerStatus;
pub use crate::function::configuration_server_state::NotedCellRegistrar;

use core::time::Duration;

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub struct ConfigurationServerState<'s, Address> {
    pub location_index: usize,
    pub status: ConfigurationServerStatus,
    pub advertisement_sent: Option<Duration>,
    pub heartbeat_sent: Duration,
    pub noted_registrars: &'s mut [Option<NotedCellRegistrar<Address>>],
}

impl<'s, Address> ConfigurationServerState<'s, Address> {
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn new(location_index: usize, noted_registrars: &'s mut [Option<NotedCellRegistrar<Address>>], started: Duration) -> Self {
        Self {
            location_index,
            status: ConfigurationServerStatus::Running,
            advertisement_sent: None,
            heartbeat_sent: started,
            noted_registrars,
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.3 Registrar Initialization
    pub fn noted_registrar_index(&self, venture_number: u8, unit_number: u16) -> Option<usize> {
        self.noted_registrars.iter().position(|entry| match entry {
            Some(noted_registrar) => noted_registrar.venture_number == venture_number && noted_registrar.unit_number == unit_number,
            None => false,
        })
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::configuration_server_state::NotedCellRegistrar;
    use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;

    #[test]
    fn finds_noted_registrars() {
        let mut noted_registrars = [None, Some(NotedCellRegistrar { venture_number: 4, unit_number: 1, meta_ams_endpoint_name: [b'a'; 63], meta_ams_endpoint_name_length: 2, address: 5u32, heartbeat_received: Duration::ZERO })];
        let configuration_server_state = ConfigurationServerState::new(0, &mut noted_registrars, Duration::ZERO);

        assert_eq!(configuration_server_state.noted_registrar_index(4, 1), Some(1));
        assert_eq!(configuration_server_state.noted_registrar_index(4, 2), None);
        assert_eq!(configuration_server_state.noted_registrars[1].as_ref().unwrap().meta_ams_endpoint_name(), b"aa");
    }
}
