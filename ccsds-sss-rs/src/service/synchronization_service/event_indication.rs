pub use crate::service::synchronization_service::SynchronizationServiceParameters;

/// CCSDS 853.0-M-1 - 3.2.5 EVENT.indication
pub struct EventIndication<Parameters: SynchronizationServiceParameters> {
    pub synchronization_service_access_point_address: Parameters::SynchronizationServiceAccessPointAddress,
    pub event_identifier: Parameters::EventIdentifier,
    pub event_time: Parameters::EventTime,
    pub event_data: Parameters::EventData,
}
