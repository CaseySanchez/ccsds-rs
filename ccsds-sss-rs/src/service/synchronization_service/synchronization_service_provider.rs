use crate::service::synchronization_service::SynchronizationServiceParameters;
use crate::service::synchronization_service::primitive::event_request::EventRequest;
use crate::service::synchronization_service::primitive::time_request::TimeRequest;

/// CCSDS 853.0-M-1 - 3 Subnetwork Synchronisation Service
pub trait SynchronizationServiceProvider<Parameters: SynchronizationServiceParameters> {
    type Error;

    /// CCSDS 853.0-M-1 - 3.2.2 TIME.request
    fn time_request(&mut self, time_request: &TimeRequest<Parameters>) -> Result<(), Self::Error>;

    /// CCSDS 853.0-M-1 - 3.2.4 EVENT.request
    fn event_request(&mut self, event_request: &EventRequest<Parameters>) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod test {
    use crate::service::synchronization_service::StartStop;
    use crate::service::synchronization_service::primitive::event_request::EventRequest;
    use crate::service::synchronization_service::primitive::time_request::TimeRequest;
    use crate::service::synchronization_service::synchronization_service_provider::SynchronizationServiceProvider;
    use crate::service::synchronization_service::test::TestParameters;

    struct RecordingProvider {
        time_requested: bool,
        start_stop: Option<StartStop>,
    }

    impl SynchronizationServiceProvider<TestParameters> for RecordingProvider {
        type Error = ();

        fn time_request(&mut self, _time_request: &TimeRequest<TestParameters>) -> Result<(), Self::Error> {
            self.time_requested = true;

            Ok(())
        }

        fn event_request(&mut self, event_request: &EventRequest<TestParameters>) -> Result<(), Self::Error> {
            self.start_stop = Some(event_request.start_stop);

            Ok(())
        }
    }

    #[test]
    fn accepts_requests() {
        let mut provider = RecordingProvider { time_requested: false, start_stop: None };

        assert_eq!(provider.time_request(&TimeRequest { synchronization_service_access_point_address: 0x01 }), Ok(()));
        assert_eq!(provider.event_request(&EventRequest { synchronization_service_access_point_address: 0x01, event_identifier: 7, start_stop: StartStop::Stop }), Ok(()));
        assert!(provider.time_requested);
        assert_eq!(provider.start_stop, Some(StartStop::Stop));
    }
}
