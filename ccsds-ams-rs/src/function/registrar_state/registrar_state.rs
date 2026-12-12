pub use crate::function::configuration_server_interrogation_procedure::Interrogation;
pub use crate::function::registrar_state::NotedRegistrar;
pub use crate::function::registrar_state::RegisteredModule;
pub use crate::function::registrar_state::RegistrarStatus;

use core::time::Duration;

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub struct RegistrarState<'s, Address> {
    pub venture_number: u8,
    pub unit_number: u16,
    pub meta_ams_endpoint_name: &'s [u8],
    pub status: RegistrarStatus,
    pub started: Duration,
    pub configuration_server_address: Option<Address>,
    pub interrogation: Option<Interrogation>,
    pub query_number: u32,
    pub configuration_server_contact: Option<Duration>,
    pub configuration_server_heartbeat_received: Duration,
    pub configuration_server_heartbeat_sent: Duration,
    pub module_heartbeat_sent: Duration,
    pub resynchronization_sent: Duration,
    pub registered_modules: &'s mut [Option<RegisteredModule<Address>>],
    pub noted_registrars: &'s mut [Option<NotedRegistrar<Address>>],
    pub reconnect_census: Option<[bool; 256]>,
    pub reconnected_modules: [bool; 256],
}

impl<'s, Address> RegistrarState<'s, Address> {
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn new(venture_number: u8, unit_number: u16, meta_ams_endpoint_name: &'s [u8], registered_modules: &'s mut [Option<RegisteredModule<Address>>], noted_registrars: &'s mut [Option<NotedRegistrar<Address>>], started: Duration) -> Self {
        Self {
            venture_number,
            unit_number,
            meta_ams_endpoint_name,
            status: RegistrarStatus::Initializing,
            started,
            configuration_server_address: None,
            interrogation: None,
            query_number: 0,
            configuration_server_contact: None,
            configuration_server_heartbeat_received: started,
            configuration_server_heartbeat_sent: started,
            module_heartbeat_sent: started,
            resynchronization_sent: started,
            registered_modules,
            noted_registrars,
            reconnect_census: None,
            reconnected_modules: [false; 256],
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.3 Meta-AMS Reference Values
    pub fn next_query_number(&mut self) -> u32 {
        self.query_number = self.query_number.wrapping_add(1);

        self.query_number
    }

    /// CCSDS 735.1-B-1 - 4.2.5 Module Registration
    pub fn registered_module_index(&self, module_number: u8) -> Option<usize> {
        self.registered_modules.iter().position(|entry| match entry {
            Some(registered_module) => registered_module.module_number == module_number,
            None => false,
        })
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::registrar_state::RegisteredModule;
    use crate::function::registrar_state::RegistrarStatus;
    use crate::function::registrar_state::registrar_state::RegistrarState;

    #[test]
    fn finds_registered_modules() {
        let mut registered_modules = [None, Some(RegisteredModule { module_number: 3, role_number: 2, address: 7u32, heartbeat_received: Duration::ZERO })];
        let mut registrar_state = RegistrarState::new(4, 1, b"host:5", &mut registered_modules, &mut [], Duration::from_secs(1));

        assert_eq!(registrar_state.status, RegistrarStatus::Initializing);
        assert_eq!(registrar_state.registered_module_index(3), Some(1));
        assert_eq!(registrar_state.registered_module_index(4), None);
        assert_eq!(registrar_state.next_query_number(), 1);
    }
}
