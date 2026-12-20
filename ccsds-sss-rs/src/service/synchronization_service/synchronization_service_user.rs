use crate::service::synchronization_service::SynchronizationServiceParameters;
use crate::service::synchronization_service::primitive::event_indication::EventIndication;
use crate::service::synchronization_service::primitive::time_indication::TimeIndication;

/// CCSDS 853.0-M-1 - 3 Subnetwork Synchronisation Service
pub trait SynchronizationServiceUser<Parameters: SynchronizationServiceParameters> {
    type Error;

    /// CCSDS 853.0-M-1 - 3.2.3 TIME.indication
    fn time_indication(&mut self, time_indication: TimeIndication<Parameters>) -> Result<(), Self::Error>;

    /// CCSDS 853.0-M-1 - 3.2.5 EVENT.indication
    fn event_indication(&mut self, event_indication: EventIndication<Parameters>) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod test {
    use crate::service::synchronization_service::primitive::event_indication::EventIndication;
    use crate::service::synchronization_service::primitive::time_indication::TimeIndication;
    use crate::service::synchronization_service::synchronization_service_user::SynchronizationServiceUser;
    use crate::service::synchronization_service::test::TestParameters;

    struct RecordingUser {
        time: Option<u64>,
        event_data: Option<u32>,
    }

    impl SynchronizationServiceUser<TestParameters> for RecordingUser {
        type Error = ();

        fn time_indication(&mut self, time_indication: TimeIndication<TestParameters>) -> Result<(), Self::Error> {
            self.time = Some(time_indication.time);

            Ok(())
        }

        fn event_indication(&mut self, event_indication: EventIndication<TestParameters>) -> Result<(), Self::Error> {
            self.event_data = Some(event_indication.event_data);

            Ok(())
        }
    }

    #[test]
    fn accepts_indications() {
        let mut user = RecordingUser { time: None, event_data: None };

        assert_eq!(user.time_indication(TimeIndication { synchronization_service_access_point_address: 0x01, time: 0x0102_0304 }), Ok(()));
        assert_eq!(user.event_indication(EventIndication { synchronization_service_access_point_address: 0x01, event_identifier: 7, event_time: 0x0506, event_data: 0x1234 }), Ok(()));
        assert_eq!(user.time, Some(0x0102_0304));
        assert_eq!(user.event_data, Some(0x1234));
    }
}
