pub mod meta_ams_module_state;

use core::time::Duration;

/// CCSDS 735.1-B-1 - 4.2.5 Module Registration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationState {
    Unregistered,
    LocatingRegistrar,
    Registering { query_number: u32, deadline: Duration },
    Registered,
    Reconnecting,
    AwaitingReconnection { query_number: u32 },
    Unregistering,
    Stopped,
}
