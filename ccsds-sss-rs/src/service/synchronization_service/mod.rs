pub mod time_request;
pub mod time_indication;
pub mod event_request;
pub mod event_indication;
pub mod synchronization_service_provider;

use core::convert::Infallible;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SynchronizationServiceProviderError<SenderError = Infallible, UserError = Infallible> {
    UnmanagedServiceAccessPointAddress,
    EventSubscriptionPoolFull,
    SenderError(SenderError),
    UserError(UserError),
}

/// CCSDS 853.0-M-1 - 3.1 Service Parameters
pub trait SynchronizationServiceParameters {
    /// CCSDS 853.0-M-1 - 3.1.2 Synchronisation Service Access Point (SYNCSAP) Address
    type SynchronizationServiceAccessPointAddress;

    /// CCSDS 853.0-M-1 - 3.1.3 Time
    type Time;

    /// CCSDS 853.0-M-1 - 3.1.4 Event ID
    type EventIdentifier;

    /// CCSDS 853.0-M-1 - 3.1.5 Event Time
    type EventTime;

    /// CCSDS 853.0-M-1 - 3.1.6 Event Data
    type EventData;
}

/// CCSDS 853.0-M-1 - 3.1.7 Start/Stop
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartStop {
    Start,
    Stop,
}

/// CCSDS 853.0-M-1 - 3.2.4.4 Effect on Receipt
pub struct EventSubscription<Parameters: SynchronizationServiceParameters> {
    pub synchronization_service_access_point_address: Parameters::SynchronizationServiceAccessPointAddress,
    pub event_identifier: Parameters::EventIdentifier,
}

#[cfg(test)]
pub(crate) mod test {
    use crate::service::synchronization_service::SynchronizationServiceParameters;

    pub(crate) struct TestParameters;

    impl SynchronizationServiceParameters for TestParameters {
        type SynchronizationServiceAccessPointAddress = u8;
        type Time = u64;
        type EventIdentifier = u16;
        type EventTime = u64;
        type EventData = u32;
    }
}
