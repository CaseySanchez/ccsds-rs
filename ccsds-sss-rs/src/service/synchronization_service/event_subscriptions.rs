pub use crate::service::synchronization_service::EventSubscription;
pub use crate::service::synchronization_service::StartStop;
pub use crate::service::synchronization_service::SynchronizationServiceParameters;
pub use crate::service::synchronization_service::EventSubscriptionsError;
pub use crate::service::synchronization_service::primitive::event_indication::EventIndication;
pub use crate::service::synchronization_service::primitive::event_request::EventRequest;

use core::slice::Iter;

/// CCSDS 853.0-M-1 - 3.2.4.4 Effect on Receipt
pub struct EventSubscriptions<'p, Parameters: SynchronizationServiceParameters> {
    pub event_subscriptions: &'p mut [Option<EventSubscription<Parameters>>],
}

impl<'p, Parameters> EventSubscriptions<'p, Parameters>
where
    Parameters: SynchronizationServiceParameters,
    Parameters::SynchronizationServiceAccessPointAddress: PartialEq + Clone,
    Parameters::EventIdentifier: PartialEq + Clone,
{
    pub fn new(event_subscriptions: &'p mut [Option<EventSubscription<Parameters>>]) -> Self {
        Self { event_subscriptions }
    }

    /// CCSDS 853.0-M-1 - 3.2.4.4 Effect on Receipt
    pub fn event_request(&mut self, event_request: &EventRequest<Parameters>) -> Result<(), EventSubscriptionsError> {
        let event_subscription_index = match self.event_subscription_index(event_request) {
            Ok(event_subscription_index) => event_subscription_index,
            Err(event_subscriptions_error) => return Err(event_subscriptions_error),
        };

        self.update_event_subscriptions(event_request, event_subscription_index);

        Ok(())
    }

    /// CCSDS 853.0-M-1 - 3.2.5 EVENT.indication
    pub fn notify_event(&self, event_identifier: Parameters::EventIdentifier, event_time: Parameters::EventTime, event_data: Parameters::EventData) -> EventNotification<'_, Parameters> {
        EventNotification {
            event_subscriptions: self.event_subscriptions.iter(),
            event_identifier,
            event_time,
            event_data,
        }
    }

    /// CCSDS 853.0-M-1 - 3.2.4.4 Effect on Receipt
    fn event_subscription_index(&self, event_request: &EventRequest<Parameters>) -> Result<Option<usize>, EventSubscriptionsError> {
        let existing_index = self.event_subscriptions.iter().position(|event_subscription| {
            matches!(event_subscription, Some(event_subscription) if event_subscription.synchronization_service_access_point_address == event_request.synchronization_service_access_point_address && event_subscription.event_identifier == event_request.event_identifier)
        });

        match (event_request.start_stop, existing_index) {
            (StartStop::Start, Some(_)) => Ok(None),
            (StartStop::Start, None) => match self.event_subscriptions.iter().position(Option::is_none) {
                Some(free_index) => Ok(Some(free_index)),
                None => Err(EventSubscriptionsError::EventSubscriptionPoolFull),
            },
            (StartStop::Stop, existing_index) => Ok(existing_index),
        }
    }

    /// CCSDS 853.0-M-1 - 3.2.4.4 Effect on Receipt
    fn update_event_subscriptions(&mut self, event_request: &EventRequest<Parameters>, event_subscription_index: Option<usize>) {
        let event_subscription = match event_request.start_stop {
            StartStop::Start => Some(EventSubscription {
                synchronization_service_access_point_address: event_request.synchronization_service_access_point_address.clone(),
                event_identifier: event_request.event_identifier.clone(),
            }),
            StartStop::Stop => None,
        };

        if let Some(event_subscription_index) = event_subscription_index
            && let Some(slot) = self.event_subscriptions.get_mut(event_subscription_index)
        {
            *slot = event_subscription;
        }
    }
}

/// CCSDS 853.0-M-1 - 3.2.5 EVENT.indication
pub struct EventNotification<'s, Parameters: SynchronizationServiceParameters> {
    event_subscriptions: Iter<'s, Option<EventSubscription<Parameters>>>,
    event_identifier: Parameters::EventIdentifier,
    event_time: Parameters::EventTime,
    event_data: Parameters::EventData,
}

impl<'s, Parameters> EventNotification<'s, Parameters>
where
    Parameters: SynchronizationServiceParameters,
    Parameters::SynchronizationServiceAccessPointAddress: Clone,
    Parameters::EventIdentifier: PartialEq + Clone,
    Parameters::EventTime: Clone,
    Parameters::EventData: Clone,
{
    /// CCSDS 853.0-M-1 - 3.2.5 EVENT.indication
    pub fn poll(&mut self) -> Option<EventIndication<Parameters>> {
        for event_subscription in self.event_subscriptions.by_ref().flatten() {
            if event_subscription.event_identifier == self.event_identifier {
                return Some(EventIndication {
                    synchronization_service_access_point_address: event_subscription.synchronization_service_access_point_address.clone(),
                    event_identifier: self.event_identifier.clone(),
                    event_time: self.event_time.clone(),
                    event_data: self.event_data.clone(),
                });
            }
        }

        None
    }
}

#[cfg(test)]
mod test {
    use crate::service::synchronization_service::EventSubscription;
    use crate::service::synchronization_service::StartStop;
    use crate::service::synchronization_service::EventSubscriptionsError;
    use crate::service::synchronization_service::primitive::event_request::EventRequest;
    use crate::service::synchronization_service::event_subscriptions::EventSubscriptions;
    use crate::service::synchronization_service::test::TestParameters;

    const TIME: u64 = 0x0102_0304;

    fn event_request(synchronization_service_access_point_address: u8, event_identifier: u16, start_stop: StartStop) -> EventRequest<TestParameters> {
        EventRequest {
            synchronization_service_access_point_address,
            event_identifier,
            start_stop,
        }
    }

    fn notified_addresses(event_subscriptions: &EventSubscriptions<'_, TestParameters>, event_identifier: u16) -> [Option<u8>; 3] {
        let mut event_notification = event_subscriptions.notify_event(event_identifier, TIME, 0xCAFE);

        [(); 3].map(|()| match event_notification.poll() {
            Some(event_indication) => {
                assert_eq!(event_indication.event_identifier, event_identifier);
                assert_eq!(event_indication.event_time, TIME);
                assert_eq!(event_indication.event_data, 0xCAFE);

                Some(event_indication.synchronization_service_access_point_address)
            },
            None => None,
        })
    }

    #[test]
    fn notifies_subscribed_users_until_stopped() {
        let mut slots: [Option<EventSubscription<TestParameters>>; 2] = [None, None];
        let mut event_subscriptions = EventSubscriptions::new(&mut slots);

        assert!(event_subscriptions.event_request(&event_request(0x01, 7, StartStop::Start)).is_ok());
        assert!(event_subscriptions.event_request(&event_request(0x02, 7, StartStop::Start)).is_ok());
        assert!(event_subscriptions.event_request(&event_request(0x02, 7, StartStop::Start)).is_ok());
        assert_eq!(notified_addresses(&event_subscriptions, 7), [Some(0x01), Some(0x02), None]);
        assert_eq!(notified_addresses(&event_subscriptions, 8), [None, None, None]);

        assert!(event_subscriptions.event_request(&event_request(0x01, 7, StartStop::Stop)).is_ok());
        assert!(event_subscriptions.event_request(&event_request(0x01, 7, StartStop::Stop)).is_ok());
        assert_eq!(notified_addresses(&event_subscriptions, 7), [Some(0x02), None, None]);
    }

    #[test]
    fn rejects_event_request_when_pool_is_full() {
        let mut slots: [Option<EventSubscription<TestParameters>>; 1] = [None];
        let mut event_subscriptions = EventSubscriptions::new(&mut slots);

        assert!(event_subscriptions.event_request(&event_request(0x01, 7, StartStop::Start)).is_ok());
        assert_eq!(event_subscriptions.event_request(&event_request(0x02, 7, StartStop::Start)).err(), Some(EventSubscriptionsError::EventSubscriptionPoolFull));
        assert_eq!(notified_addresses(&event_subscriptions, 7), [Some(0x01), None, None]);
    }
}
