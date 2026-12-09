pub use crate::service::synchronization_service::EventSubscription;
pub use crate::service::synchronization_service::StartStop;
pub use crate::service::synchronization_service::SynchronizationServiceParameters;
pub use crate::service::synchronization_service::SynchronizationServiceProviderError;
pub use crate::service::synchronization_service::event_indication::EventIndication;
pub use crate::service::synchronization_service::event_request::EventRequest;
pub use crate::service::synchronization_service::time_indication::TimeIndication;
pub use crate::service::synchronization_service::time_request::TimeRequest;

use core::convert::Infallible;

use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

/// CCSDS 853.0-M-1 - 3 Subnetwork Synchronisation Service
pub struct SynchronizationServiceProvider<'c, 'p, Parameters: SynchronizationServiceParameters, Sender> {
    pub service_access_point_addresses: &'c [Parameters::SynchronizationServiceAccessPointAddress],
    pub event_subscriptions: &'p mut [Option<EventSubscription<Parameters>>],
    pub sender: Sender,
}

impl<'c, 'p, Parameters, Sender> SynchronizationServiceProvider<'c, 'p, Parameters, Sender>
where
    Parameters: SynchronizationServiceParameters,
    Parameters::SynchronizationServiceAccessPointAddress: PartialEq + Clone,
    Parameters::EventIdentifier: PartialEq + Clone,
{
    /// CCSDS 853.0-M-1 - 4.3 MIB Guidance
    pub fn new(service_access_point_addresses: &'c [Parameters::SynchronizationServiceAccessPointAddress], event_subscriptions: &'p mut [Option<EventSubscription<Parameters>>], sender: Sender) -> Self {
        Self {
            service_access_point_addresses,
            event_subscriptions,
            sender,
        }
    }

    /// CCSDS 853.0-M-1 - 3.2.3 TIME.indication
    pub fn deliver_time_indication_sync<User, UserError>(&self, time_indication: &TimeIndication<Parameters>, user: &mut User) -> Result<(), SynchronizationServiceProviderError<Infallible, UserError>>
    where
        User: SyncSender<TimeIndication<Parameters>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&time_indication.synchronization_service_access_point_address) {
            return Err(SynchronizationServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(time_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(SynchronizationServiceProviderError::UserError(user_error)),
        }
    }

    /// CCSDS 853.0-M-1 - 3.2.3 TIME.indication
    pub async fn deliver_time_indication_async<User, UserError>(&self, time_indication: &TimeIndication<Parameters>, user: &mut User) -> Result<(), SynchronizationServiceProviderError<Infallible, UserError>>
    where
        User: AsyncSender<TimeIndication<Parameters>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&time_indication.synchronization_service_access_point_address) {
            return Err(SynchronizationServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(time_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(SynchronizationServiceProviderError::UserError(user_error)),
        }
    }

    /// CCSDS 853.0-M-1 - 3.2.5 EVENT.indication
    pub fn notify_event_sync<User, UserError>(&self, event_identifier: &Parameters::EventIdentifier, event_time: &Parameters::EventTime, event_data: &Parameters::EventData, user: &mut User) -> Result<(), SynchronizationServiceProviderError<Infallible, UserError>>
    where
        Parameters::EventTime: Clone,
        Parameters::EventData: Clone,
        User: SyncSender<EventIndication<Parameters>, Error = UserError>,
    {
        for event_subscription in self.event_subscriptions.iter().flatten() {
            if event_subscription.event_identifier != *event_identifier {
                continue;
            }

            let event_indication = event_indication(event_subscription, event_time, event_data);

            if let Err(user_error) = user.send(&event_indication) {
                return Err(SynchronizationServiceProviderError::UserError(user_error));
            }
        }

        Ok(())
    }

    /// CCSDS 853.0-M-1 - 3.2.5 EVENT.indication
    pub async fn notify_event_async<User, UserError>(&self, event_identifier: &Parameters::EventIdentifier, event_time: &Parameters::EventTime, event_data: &Parameters::EventData, user: &mut User) -> Result<(), SynchronizationServiceProviderError<Infallible, UserError>>
    where
        Parameters::EventTime: Clone,
        Parameters::EventData: Clone,
        User: AsyncSender<EventIndication<Parameters>, Error = UserError>,
    {
        for event_subscription in self.event_subscriptions.iter().flatten() {
            if event_subscription.event_identifier != *event_identifier {
                continue;
            }

            let event_indication = event_indication(event_subscription, event_time, event_data);

            if let Err(user_error) = user.send(&event_indication).await {
                return Err(SynchronizationServiceProviderError::UserError(user_error));
            }
        }

        Ok(())
    }

    /// CCSDS 853.0-M-1 - 3.2.4.4 Effect on Receipt
    fn event_subscription_index<SenderError>(&self, event_request: &EventRequest<Parameters>) -> Result<Option<usize>, SynchronizationServiceProviderError<SenderError>> {
        if !self.service_access_point_addresses.contains(&event_request.synchronization_service_access_point_address) {
            return Err(SynchronizationServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        let existing_index = self.event_subscriptions.iter().position(|event_subscription| {
            matches!(event_subscription, Some(event_subscription) if event_subscription.synchronization_service_access_point_address == event_request.synchronization_service_access_point_address && event_subscription.event_identifier == event_request.event_identifier)
        });

        match (event_request.start_stop, existing_index) {
            (StartStop::Start, Some(_)) => Ok(None),
            (StartStop::Start, None) => {
                match self.event_subscriptions.iter().position(Option::is_none) {
                    Some(free_index) => Ok(Some(free_index)),
                    None => Err(SynchronizationServiceProviderError::EventSubscriptionPoolFull),
                }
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
fn event_indication<Parameters>(event_subscription: &EventSubscription<Parameters>, event_time: &Parameters::EventTime, event_data: &Parameters::EventData) -> EventIndication<Parameters>
where
    Parameters: SynchronizationServiceParameters,
    Parameters::SynchronizationServiceAccessPointAddress: Clone,
    Parameters::EventIdentifier: Clone,
    Parameters::EventTime: Clone,
    Parameters::EventData: Clone,
{
    EventIndication {
        synchronization_service_access_point_address: event_subscription.synchronization_service_access_point_address.clone(),
        event_identifier: event_subscription.event_identifier.clone(),
        event_time: event_time.clone(),
        event_data: event_data.clone(),
    }
}

impl<'c, 'p, Parameters, Sender, SenderError> SyncSender<TimeRequest<Parameters>> for SynchronizationServiceProvider<'c, 'p, Parameters, Sender>
where
    Parameters: SynchronizationServiceParameters,
    Sender: SyncSender<TimeRequest<Parameters>, Error = SenderError>,
{
    type Error = SynchronizationServiceProviderError<SenderError>;

    /// CCSDS 853.0-M-1 - 3.2.2.4 Effect on Receipt
    fn send(&mut self, time_request: &TimeRequest<Parameters>) -> Result<(), Self::Error> {
        match self.sender.send(time_request) {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(SynchronizationServiceProviderError::SenderError(sender_error)),
        }
    }
}

impl<'c, 'p, Parameters, Sender, SenderError> AsyncSender<TimeRequest<Parameters>> for SynchronizationServiceProvider<'c, 'p, Parameters, Sender>
where
    Parameters: SynchronizationServiceParameters,
    Sender: AsyncSender<TimeRequest<Parameters>, Error = SenderError>,
{
    type Error = SynchronizationServiceProviderError<SenderError>;

    /// CCSDS 853.0-M-1 - 3.2.2.4 Effect on Receipt
    async fn send(&mut self, time_request: &TimeRequest<Parameters>) -> Result<(), Self::Error> {
        match self.sender.send(time_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(SynchronizationServiceProviderError::SenderError(sender_error)),
        }
    }
}

impl<'c, 'p, Parameters, Sender, SenderError> SyncSender<EventRequest<Parameters>> for SynchronizationServiceProvider<'c, 'p, Parameters, Sender>
where
    Parameters: SynchronizationServiceParameters,
    Parameters::SynchronizationServiceAccessPointAddress: PartialEq + Clone,
    Parameters::EventIdentifier: PartialEq + Clone,
    Sender: SyncSender<EventRequest<Parameters>, Error = SenderError>,
{
    type Error = SynchronizationServiceProviderError<SenderError>;

    /// CCSDS 853.0-M-1 - 3.2.4.4 Effect on Receipt
    fn send(&mut self, event_request: &EventRequest<Parameters>) -> Result<(), Self::Error> {
        let event_subscription_index = match self.event_subscription_index(event_request) {
            Ok(event_subscription_index) => event_subscription_index,
            Err(synchronization_service_provider_error) => return Err(synchronization_service_provider_error),
        };

        if let Err(sender_error) = self.sender.send(event_request) {
            return Err(SynchronizationServiceProviderError::SenderError(sender_error));
        }

        self.update_event_subscriptions(event_request, event_subscription_index);

        Ok(())
    }
}

impl<'c, 'p, Parameters, Sender, SenderError> AsyncSender<EventRequest<Parameters>> for SynchronizationServiceProvider<'c, 'p, Parameters, Sender>
where
    Parameters: SynchronizationServiceParameters,
    Parameters::SynchronizationServiceAccessPointAddress: PartialEq + Clone,
    Parameters::EventIdentifier: PartialEq + Clone,
    Sender: AsyncSender<EventRequest<Parameters>, Error = SenderError>,
{
    type Error = SynchronizationServiceProviderError<SenderError>;

    /// CCSDS 853.0-M-1 - 3.2.4.4 Effect on Receipt
    async fn send(&mut self, event_request: &EventRequest<Parameters>) -> Result<(), Self::Error> {
        let event_subscription_index = match self.event_subscription_index(event_request) {
            Ok(event_subscription_index) => event_subscription_index,
            Err(synchronization_service_provider_error) => return Err(synchronization_service_provider_error),
        };

        if let Err(sender_error) = self.sender.send(event_request).await {
            return Err(SynchronizationServiceProviderError::SenderError(sender_error));
        }

        self.update_event_subscriptions(event_request, event_subscription_index);

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use core::convert::Infallible;
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::service::synchronization_service::EventSubscription;
    use crate::service::synchronization_service::StartStop;
    use crate::service::synchronization_service::SynchronizationServiceProviderError;
    use crate::service::synchronization_service::event_indication::EventIndication;
    use crate::service::synchronization_service::event_request::EventRequest;
    use crate::service::synchronization_service::synchronization_service_provider::SynchronizationServiceProvider;
    use crate::service::synchronization_service::test::TestParameters;
    use crate::service::synchronization_service::time_indication::TimeIndication;
    use crate::service::synchronization_service::time_request::TimeRequest;

    const SERVICE_ACCESS_POINT_ADDRESSES: [u8; 2] = [0x01, 0x02];
    const TIME: u64 = 0x0102_0304;

    #[derive(Default)]
    struct Loopback {
        time_requests: usize,
        event_requests: usize,
        last_time_request_address: Option<u8>,
    }

    impl SyncSender<TimeRequest<TestParameters>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, time_request: &TimeRequest<TestParameters>) -> Result<(), Self::Error> {
            self.time_requests += 1;
            self.last_time_request_address = Some(time_request.synchronization_service_access_point_address);

            Ok(())
        }
    }

    impl AsyncSender<TimeRequest<TestParameters>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, time_request: &TimeRequest<TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, time_request);

            async move { result }
        }
    }

    impl SyncSender<EventRequest<TestParameters>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, _event_request: &EventRequest<TestParameters>) -> Result<(), Self::Error> {
            self.event_requests += 1;

            Ok(())
        }
    }

    impl AsyncSender<EventRequest<TestParameters>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, event_request: &EventRequest<TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, event_request);

            async move { result }
        }
    }

    #[derive(Default)]
    struct RecordingUser {
        time: Option<u64>,
        event_indications: usize,
        last_event_address: Option<u8>,
        last_event_data: Option<u32>,
    }

    impl SyncSender<TimeIndication<TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, time_indication: &TimeIndication<TestParameters>) -> Result<(), Self::Error> {
            self.time = Some(time_indication.time);

            Ok(())
        }
    }

    impl AsyncSender<TimeIndication<TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, time_indication: &TimeIndication<TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, time_indication);

            async move { result }
        }
    }

    impl SyncSender<EventIndication<TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, event_indication: &EventIndication<TestParameters>) -> Result<(), Self::Error> {
            self.event_indications += 1;
            self.last_event_address = Some(event_indication.synchronization_service_access_point_address);
            self.last_event_data = Some(event_indication.event_data);

            Ok(())
        }
    }

    impl AsyncSender<EventIndication<TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, event_indication: &EventIndication<TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, event_indication);

            async move { result }
        }
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    fn event_request(synchronization_service_access_point_address: u8, event_identifier: u16, start_stop: StartStop) -> EventRequest<TestParameters> {
        EventRequest {
            synchronization_service_access_point_address,
            event_identifier,
            start_stop,
        }
    }

    #[test]
    fn delivers_time_end_to_end_synchronously() {
        let mut event_subscriptions: [Option<EventSubscription<TestParameters>>; 0] = [];
        let mut provider = SynchronizationServiceProvider::new(&SERVICE_ACCESS_POINT_ADDRESSES, &mut event_subscriptions, Loopback::default());
        let mut user = RecordingUser::default();

        assert_eq!(SyncSender::send(&mut provider, &TimeRequest::<TestParameters> { synchronization_service_access_point_address: 0x01 }), Ok(()));

        let synchronization_service_access_point_address = match provider.sender.last_time_request_address {
            Some(synchronization_service_access_point_address) => synchronization_service_access_point_address,
            None => panic!("missing time request"),
        };

        let time_indication = TimeIndication::<TestParameters> {
            synchronization_service_access_point_address,
            time: TIME,
        };

        assert_eq!(provider.deliver_time_indication_sync(&time_indication, &mut user), Ok(()));
        assert_eq!(user.time, Some(TIME));
    }

    #[test]
    fn delivers_time_end_to_end_asynchronously() {
        let mut event_subscriptions: [Option<EventSubscription<TestParameters>>; 0] = [];
        let mut provider = SynchronizationServiceProvider::new(&SERVICE_ACCESS_POINT_ADDRESSES, &mut event_subscriptions, Loopback::default());
        let mut user = RecordingUser::default();

        assert_eq!(block_on(AsyncSender::send(&mut provider, &TimeRequest::<TestParameters> { synchronization_service_access_point_address: 0x02 })), Ok(()));
        assert_eq!(block_on(provider.deliver_time_indication_async(&TimeIndication::<TestParameters> { synchronization_service_access_point_address: 0x02, time: TIME }, &mut user)), Ok(()));
        assert_eq!(user.time, Some(TIME));
        assert_eq!(provider.sender.time_requests, 1);
    }

    #[test]
    fn delivers_unsolicited_time_indication_to_managed_address_only() {
        let mut event_subscriptions: [Option<EventSubscription<TestParameters>>; 0] = [];
        let provider = SynchronizationServiceProvider::new(&SERVICE_ACCESS_POINT_ADDRESSES, &mut event_subscriptions, Loopback::default());
        let mut user = RecordingUser::default();

        assert_eq!(provider.deliver_time_indication_sync(&TimeIndication::<TestParameters> { synchronization_service_access_point_address: 0x03, time: TIME }, &mut user), Err(SynchronizationServiceProviderError::UnmanagedServiceAccessPointAddress));
        assert_eq!(user.time, None);
    }

    #[test]
    fn notifies_subscribed_users_until_stopped_synchronously() {
        let mut event_subscriptions: [Option<EventSubscription<TestParameters>>; 2] = [None, None];
        let mut provider = SynchronizationServiceProvider::new(&SERVICE_ACCESS_POINT_ADDRESSES, &mut event_subscriptions, Loopback::default());
        let mut user = RecordingUser::default();

        assert_eq!(SyncSender::send(&mut provider, &event_request(0x01, 7, StartStop::Start)), Ok(()));
        assert_eq!(SyncSender::send(&mut provider, &event_request(0x02, 7, StartStop::Start)), Ok(()));
        assert_eq!(SyncSender::send(&mut provider, &event_request(0x02, 7, StartStop::Start)), Ok(()));
        assert_eq!(provider.notify_event_sync(&7, &TIME, &0xCAFE, &mut user), Ok(()));
        assert_eq!(user.event_indications, 2);
        assert_eq!(user.last_event_data, Some(0xCAFE));

        assert_eq!(provider.notify_event_sync(&8, &TIME, &0xBEEF, &mut user), Ok(()));
        assert_eq!(user.event_indications, 2);

        assert_eq!(SyncSender::send(&mut provider, &event_request(0x01, 7, StartStop::Stop)), Ok(()));
        assert_eq!(SyncSender::send(&mut provider, &event_request(0x01, 7, StartStop::Stop)), Ok(()));
        assert_eq!(provider.notify_event_sync(&7, &TIME, &0xF00D, &mut user), Ok(()));
        assert_eq!(user.event_indications, 3);
        assert_eq!(user.last_event_address, Some(0x02));
        assert_eq!(provider.sender.event_requests, 5);
    }

    #[test]
    fn notifies_subscribed_users_asynchronously() {
        let mut event_subscriptions: [Option<EventSubscription<TestParameters>>; 1] = [None];
        let mut provider = SynchronizationServiceProvider::new(&SERVICE_ACCESS_POINT_ADDRESSES, &mut event_subscriptions, Loopback::default());
        let mut user = RecordingUser::default();

        assert_eq!(block_on(AsyncSender::send(&mut provider, &event_request(0x01, 9, StartStop::Start))), Ok(()));
        assert_eq!(block_on(provider.notify_event_async(&9, &TIME, &0x1234, &mut user)), Ok(()));
        assert_eq!(user.event_indications, 1);
        assert_eq!(user.last_event_address, Some(0x01));
    }

    #[test]
    fn rejects_event_request_when_pool_is_full() {
        let mut event_subscriptions: [Option<EventSubscription<TestParameters>>; 1] = [None];
        let mut provider = SynchronizationServiceProvider::new(&SERVICE_ACCESS_POINT_ADDRESSES, &mut event_subscriptions, Loopback::default());

        assert_eq!(SyncSender::send(&mut provider, &event_request(0x01, 7, StartStop::Start)), Ok(()));
        assert_eq!(SyncSender::send(&mut provider, &event_request(0x02, 7, StartStop::Start)), Err(SynchronizationServiceProviderError::EventSubscriptionPoolFull));
        assert_eq!(provider.sender.event_requests, 1);
    }

    #[test]
    fn rejects_event_request_from_unmanaged_address() {
        let mut event_subscriptions: [Option<EventSubscription<TestParameters>>; 1] = [None];
        let mut provider = SynchronizationServiceProvider::new(&SERVICE_ACCESS_POINT_ADDRESSES, &mut event_subscriptions, Loopback::default());

        assert_eq!(SyncSender::send(&mut provider, &event_request(0x03, 7, StartStop::Start)), Err(SynchronizationServiceProviderError::UnmanagedServiceAccessPointAddress));
        assert_eq!(provider.sender.event_requests, 0);
    }
}
