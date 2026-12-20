pub use crate::service::synchronization_service::StartStop;
pub use crate::service::synchronization_service::SynchronizationServiceParameters;

/// CCSDS 853.0-M-1 - 3.2.4 EVENT.request
pub struct EventRequest<Parameters: SynchronizationServiceParameters> {
    pub synchronization_service_access_point_address: Parameters::SynchronizationServiceAccessPointAddress,
    pub event_identifier: Parameters::EventIdentifier,
    pub start_stop: StartStop,
}

#[cfg(test)]
mod test {
    use crate::service::synchronization_service::StartStop;
    use crate::service::synchronization_service::primitive::event_request::EventRequest;
    use crate::service::synchronization_service::test::TestParameters;

    #[test]
    fn carries_parameters() {
        let event_request = EventRequest::<TestParameters> {
            synchronization_service_access_point_address: 0x01,
            event_identifier: 7,
            start_stop: StartStop::Stop,
        };

        assert_eq!(event_request.synchronization_service_access_point_address, 0x01);
        assert_eq!(event_request.event_identifier, 7);
        assert_eq!(event_request.start_stop, StartStop::Stop);
    }
}
