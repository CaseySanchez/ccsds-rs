pub use crate::service::synchronization_service::StartStop;
pub use crate::service::synchronization_service::SynchronizationServiceParameters;

/// CCSDS 853.0-M-1 - 3.2.4 EVENT.request
pub struct EventRequest<Parameters: SynchronizationServiceParameters> {
    pub synchronization_service_access_point_address: Parameters::SynchronizationServiceAccessPointAddress,
    pub event_identifier: Parameters::EventIdentifier,
    pub start_stop: StartStop,
}
