pub use crate::function::configuration_server_interrogation_procedure::Interrogation;
pub use crate::function::meta_ams_module_state::RegistrationState;

use core::time::Duration;

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub struct MetaAmsModuleState<'s, Address> {
    pub registration_state: RegistrationState,
    pub venture_number: u8,
    pub registrar_address: Option<Address>,
    pub configuration_server_address: Option<Address>,
    pub interrogation: Option<Interrogation>,
    pub query_number: u32,
    pub heartbeat_sent: Duration,
    pub heartbeat_received: Duration,
    pub contact_summary: &'s mut [u8],
    pub contact_summary_length: usize,
}

impl<'s, Address> MetaAmsModuleState<'s, Address> {
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn new(contact_summary: &'s mut [u8]) -> Self {
        Self {
            registration_state: RegistrationState::Unregistered,
            venture_number: 0,
            registrar_address: None,
            configuration_server_address: None,
            interrogation: None,
            query_number: 0,
            heartbeat_sent: Duration::ZERO,
            heartbeat_received: Duration::ZERO,
            contact_summary,
            contact_summary_length: 0,
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.3 Meta-AMS Reference Values
    pub fn next_query_number(&mut self) -> u32 {
        self.query_number = self.query_number.wrapping_add(1);

        self.query_number
    }

    /// CCSDS 735.1-B-1 - 5.1.5.9 Contact Summary
    pub fn contact_summary(&self) -> &[u8] {
        match self.contact_summary.get(..self.contact_summary_length) {
            Some(contact_summary) => contact_summary,
            None => &[],
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::meta_ams_module_state::RegistrationState;
    use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;

    #[test]
    fn assigns_sequential_query_numbers() {
        let mut contact_summary = [1u8, 2, 3];
        let mut meta_ams_module_state = MetaAmsModuleState::<u32>::new(&mut contact_summary);

        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::Unregistered);
        assert_eq!(meta_ams_module_state.next_query_number(), 1);
        assert_eq!(meta_ams_module_state.next_query_number(), 2);
        assert_eq!(meta_ams_module_state.contact_summary(), &[]);

        meta_ams_module_state.contact_summary_length = 2;

        assert_eq!(meta_ams_module_state.contact_summary(), &[1, 2]);
    }
}
