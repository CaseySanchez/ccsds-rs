pub mod synchronization_service;

#[cfg(test)]
mod test {
    use crate::service::synchronization_service::EventSubscription;
    use crate::service::synchronization_service::StartStop;
    use crate::service::synchronization_service::event_subscriptions::EventSubscriptions;
    use crate::service::synchronization_service::primitive::event_indication::EventIndication;
    use crate::service::synchronization_service::primitive::event_request::EventRequest;
    use crate::service::synchronization_service::primitive::time_indication::TimeIndication;
    use crate::service::synchronization_service::primitive::time_request::TimeRequest;
    use crate::service::synchronization_service::synchronization_service_provider::SynchronizationServiceProvider;
    use crate::service::synchronization_service::synchronization_service_user::SynchronizationServiceUser;
    use crate::service::synchronization_service::test::TestParameters;

    struct TestUser {
        time: Option<u64>,
        event_addresses: [Option<u8>; 2],
        event_count: usize,
    }

    impl SynchronizationServiceUser<TestParameters> for TestUser {
        type Error = ();

        fn time_indication(&mut self, time_indication: TimeIndication<TestParameters>) -> Result<(), Self::Error> {
            self.time = Some(time_indication.time);

            Ok(())
        }

        fn event_indication(&mut self, event_indication: EventIndication<TestParameters>) -> Result<(), Self::Error> {
            match self.event_addresses.get_mut(self.event_count) {
                Some(event_address) => *event_address = Some(event_indication.synchronization_service_access_point_address),
                None => return Err(()),
            }

            self.event_count += 1;

            Ok(())
        }
    }

    struct TestSubnetwork<'p, 'u> {
        time: u64,
        event_subscriptions: EventSubscriptions<'p, TestParameters>,
        user: &'u mut TestUser,
    }

    impl TestSubnetwork<'_, '_> {
        fn signal_event(&mut self, event_identifier: u16, event_data: u32) -> Result<(), ()> {
            let mut event_notification = self.event_subscriptions.notify_event(event_identifier, self.time, event_data);

            while let Some(event_indication) = event_notification.poll() {
                if let Err(user_error) = self.user.event_indication(event_indication) {
                    return Err(user_error);
                }
            }

            Ok(())
        }
    }

    impl SynchronizationServiceProvider<TestParameters> for TestSubnetwork<'_, '_> {
        type Error = ();

        fn time_request(&mut self, time_request: &TimeRequest<TestParameters>) -> Result<(), Self::Error> {
            self.user.time_indication(TimeIndication { synchronization_service_access_point_address: time_request.synchronization_service_access_point_address, time: self.time })
        }

        fn event_request(&mut self, event_request: &EventRequest<TestParameters>) -> Result<(), Self::Error> {
            match self.event_subscriptions.event_request(event_request) {
                Ok(()) => Ok(()),
                Err(_event_subscriptions_error) => Err(()),
            }
        }
    }

    #[test]
    fn delivers_time_and_events_end_to_end() {
        let mut slots: [Option<EventSubscription<TestParameters>>; 2] = [None, None];
        let mut user = TestUser { time: None, event_addresses: [None, None], event_count: 0 };
        let mut subnetwork = TestSubnetwork { time: 0x0102_0304, event_subscriptions: EventSubscriptions::new(&mut slots), user: &mut user };

        assert_eq!(subnetwork.time_request(&TimeRequest { synchronization_service_access_point_address: 0x01 }), Ok(()));
        assert_eq!(subnetwork.event_request(&EventRequest { synchronization_service_access_point_address: 0x01, event_identifier: 9, start_stop: StartStop::Start }), Ok(()));
        assert_eq!(subnetwork.event_request(&EventRequest { synchronization_service_access_point_address: 0x02, event_identifier: 9, start_stop: StartStop::Start }), Ok(()));
        assert_eq!(subnetwork.signal_event(9, 0x1234), Ok(()));
        assert_eq!(subnetwork.event_request(&EventRequest { synchronization_service_access_point_address: 0x01, event_identifier: 9, start_stop: StartStop::Stop }), Ok(()));
        assert_eq!(subnetwork.signal_event(8, 0x5678), Ok(()));
        assert_eq!(user.time, Some(0x0102_0304));
        assert_eq!(user.event_addresses, [Some(0x01), Some(0x02)]);
        assert_eq!(user.event_count, 2);
    }
}
