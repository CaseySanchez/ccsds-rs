use core::future::pending;
use core::pin::pin;

use ccsds_io_rs::alarm::Alarm;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::provider_error::DeliverProviderErrors;
use ccsds_io_rs::provider_error::FailedExpiration;
use ccsds_io_rs::provider_error::HandleProviderError;
use ccsds_io_rs::provider_error::Polling;
use ccsds_io_rs::provider_error::ReturnProviderErrors;
use ccsds_io_rs::receive::Receive;
use ccsds_io_rs::receive::ReceivedOctets;
use ccsds_io_rs::select::Selected3;
use ccsds_io_rs::select::select3;

pub use crate::service::bundle_protocol_agent::AsyncBundleProtocolAgentError;
pub use crate::service::bundle_protocol_agent::BundleProtocolAgentInput;
pub use crate::service::bundle_protocol_agent::bundle_protocol_agent::BundleProtocolAgent;

use crate::function::Routing;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::service::bundle_protocol_agent::BundleProtocolAgentError;
use crate::service::bundle_protocol_agent::BundleProtocolAgentOutput;
use crate::service::bundle_protocol_agent::Clock;
use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
use crate::service::bundle_protocol_service::cancel_request::CancelRequest;
use crate::service::bundle_protocol_service::change_registration_state_request::ChangeRegistrationStateRequest;
use crate::service::bundle_protocol_service::deregister_request::DeregisterRequest;
use crate::service::bundle_protocol_service::local_bundle_identifier_indication::LocalBundleIdentifierIndication;
use crate::service::bundle_protocol_service::poll_request::PollRequest;
use crate::service::bundle_protocol_service::register_request::RegisterRequest;
use crate::service::bundle_protocol_service::send_request::SendRequest;

/// RFC 5050 - 5 Bundle Processing
enum Event<'b> {
    BundleProtocolAgentInput(BundleProtocolAgentInput<'b, &'b [u8]>),
    Bundle(&'b [u8]),
    Expiration,
}

/// RFC 5050 - 5 Bundle Processing
pub struct AsyncBundleProtocolAgent<'s, Mib, AgentClock, Route: Routing, Lower, User> {
    bundle_protocol_agent: BundleProtocolAgent<'s, Mib, AgentClock, Route>,
    lower: Lower,
    user: User,
}

impl<'s, Mib, AgentClock, Route, Lower, User> AsyncBundleProtocolAgent<'s, Mib, AgentClock, Route, Lower, User>
where
    Mib: ManagementInformationBase,
    AgentClock: Clock + Alarm<Instant = DelayTolerantNetworkingTime>,
    Route: Routing,
    Lower: for<'a> Deliver<ConvergenceLayerRequest<'a, Route::Neighbor>> + Receive,
    for<'b> Lower::Item<'b>: ReceivedOctets<'b>,
    User: for<'a> Deliver<BundleDeliveryIndication<'a, &'a [u8]>> + Deliver<LocalBundleIdentifierIndication>,
{
    /// RFC 5050 - 5 Bundle Processing
    pub fn new(bundle_protocol_agent: BundleProtocolAgent<'s, Mib, AgentClock, Route>, lower: Lower, user: User) -> Self {
        Self {
            bundle_protocol_agent,
            lower,
            user,
        }
    }

    pub fn bundle_protocol_agent(&self) -> &BundleProtocolAgent<'s, Mib, AgentClock, Route> {
        &self.bundle_protocol_agent
    }

    pub fn bundle_protocol_agent_mut(&mut self) -> &mut BundleProtocolAgent<'s, Mib, AgentClock, Route> {
        &mut self.bundle_protocol_agent
    }

    pub fn lower(&self) -> &Lower {
        &self.lower
    }

    pub fn lower_mut(&mut self) -> &mut Lower {
        &mut self.lower
    }

    pub fn user(&self) -> &User {
        &self.user
    }

    pub fn user_mut(&mut self) -> &mut User {
        &mut self.user
    }

    /// CCSDS 734.2-B-1 - 4.4.1 Register.request
    pub async fn register_request(&mut self, register_request: RegisterRequest) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        let result = self.bundle_protocol_agent.register_request(register_request);

        Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 734.2-B-1 - 4.4.2 Deregister.request
    pub async fn deregister_request(&mut self, deregister_request: DeregisterRequest) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        let result = self.bundle_protocol_agent.deregister_request(deregister_request);

        Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 734.2-B-1 - 4.4.3 ChangeRegistrationState.request
    pub async fn change_registration_state_request(&mut self, change_registration_state_request: ChangeRegistrationStateRequest) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        let result = self.bundle_protocol_agent.change_registration_state_request(change_registration_state_request);

        Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 734.2-B-1 - 4.4.4 Send.request
    pub async fn send_request<ApplicationDataUnit: AsRef<[u8]>>(&mut self, send_request: SendRequest<'_, ApplicationDataUnit>) -> Result<LocalBundleIdentifierIndication, AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        let local_bundle_identifier_indication = match self.bundle_protocol_agent.send_request(send_request) {
            Ok(local_bundle_identifier_indication) => local_bundle_identifier_indication,
            Err(bundle_protocol_agent_error) => return Err(AsyncBundleProtocolAgentError::BundleProtocolAgentError(bundle_protocol_agent_error)),
        };

        match Self::deliver(&mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await {
            Ok(()) => Ok(local_bundle_identifier_indication),
            Err(async_bundle_protocol_agent_error) => Err(async_bundle_protocol_agent_error),
        }
    }

    /// CCSDS 734.2-B-1 - 4.4.5 Cancel.request
    pub async fn cancel_request(&mut self, cancel_request: CancelRequest) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        let result = self.bundle_protocol_agent.cancel_request(cancel_request);

        Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 734.2-B-1 - 4.4.6 Poll.request
    pub async fn poll_request(&mut self, poll_request: PollRequest) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        let result = self.bundle_protocol_agent.poll_request(poll_request);

        Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5050 - 7.2 Summary of Convergence Layer Services
    pub async fn receive(&mut self, buffer: &mut [u8]) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        let bundle = match self.lower.receive(buffer).await {
            Ok(bundle) => bundle.into_octets(),
            Err(lower_error) => return Err(AsyncBundleProtocolAgentError::LowerError(lower_error)),
        };

        Self::receive_bundle(&mut self.bundle_protocol_agent, bundle, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5050 - 5.5 Bundle Expiration
    pub async fn expire_timers(&mut self) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        let result = self.bundle_protocol_agent.expire_timers();

        Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5050 - 5 Bundle Processing
    pub async fn input<ApplicationDataUnit: AsRef<[u8]>>(&mut self, bundle_protocol_agent_input: BundleProtocolAgentInput<'_, ApplicationDataUnit>) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        self.apply(bundle_protocol_agent_input, &mut ReturnProviderErrors).await
    }

    /// RFC 5050 - 5 Bundle Processing
    pub async fn run<Inputs>(&mut self, inputs: &mut Inputs, input_buffer: &mut [u8], bundle_buffer: &mut [u8]) -> AsyncBundleProtocolAgentError<Lower::Error, User::Error, Inputs::Error>
    where
        Inputs: for<'b> Receive<Item<'b> = BundleProtocolAgentInput<'b, &'b [u8]>>,
        User: Deliver<BundleProtocolAgentError>,
    {
        let mut failed_expiration = FailedExpiration::new();

        loop {
            let next_expiration = self.bundle_protocol_agent.next_expiration();
            let awaited_expiration = failed_expiration.awaited(next_expiration);
            let mut deliver_provider_errors = DeliverProviderErrors::new();

            let event = {
                let bundle_protocol_agent_input = pin!(inputs.receive(&mut *input_buffer));
                let bundle = pin!(self.lower.receive(&mut *bundle_buffer));
                let expiration = pin!(Self::wait_until(&mut self.bundle_protocol_agent.clock, awaited_expiration));

                match select3(bundle_protocol_agent_input, bundle, expiration).await {
                    Selected3::First(Ok(bundle_protocol_agent_input)) => Event::BundleProtocolAgentInput(bundle_protocol_agent_input),
                    Selected3::First(Err(input_error)) => return AsyncBundleProtocolAgentError::InputError(input_error),
                    Selected3::Second(Ok(bundle)) => Event::Bundle(bundle.into_octets()),
                    Selected3::Second(Err(lower_error)) => return AsyncBundleProtocolAgentError::LowerError(lower_error),
                    Selected3::Third(()) => Event::Expiration,
                }
            };

            let is_expiration = matches!(event, Event::Expiration);

            let result = match event {
                Event::BundleProtocolAgentInput(bundle_protocol_agent_input) => self.apply(bundle_protocol_agent_input, &mut deliver_provider_errors).await,
                Event::Bundle(bundle) => Self::receive_bundle(&mut self.bundle_protocol_agent, bundle, &mut self.lower, &mut self.user, &mut deliver_provider_errors).await,
                Event::Expiration => {
                    let result = self.bundle_protocol_agent.expire_timers();

                    Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, &mut deliver_provider_errors).await
                },
            };

            if let Err(async_bundle_protocol_agent_error) = result {
                return match async_bundle_protocol_agent_error {
                    AsyncBundleProtocolAgentError::BundleProtocolAgentError(bundle_protocol_agent_error) => AsyncBundleProtocolAgentError::BundleProtocolAgentError(bundle_protocol_agent_error),
                    AsyncBundleProtocolAgentError::LowerError(lower_error) => AsyncBundleProtocolAgentError::LowerError(lower_error),
                    AsyncBundleProtocolAgentError::UserError(user_error) => AsyncBundleProtocolAgentError::UserError(user_error),
                };
            }

            if !is_expiration {
                failed_expiration.reset();
            } else if deliver_provider_errors.count() > 0 {
                failed_expiration.record(next_expiration);
            }
        }
    }

    /// RFC 5050 - 5 Bundle Processing
    async fn apply<ApplicationDataUnit: AsRef<[u8]>, Handler: HandleProviderError<BundleProtocolAgentError, User>>(&mut self, bundle_protocol_agent_input: BundleProtocolAgentInput<'_, ApplicationDataUnit>, provider_error_handler: &mut Handler) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        match bundle_protocol_agent_input {
            BundleProtocolAgentInput::RegisterRequest(register_request) => {
                let result = self.bundle_protocol_agent.register_request(register_request);

                Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, provider_error_handler).await
            },
            BundleProtocolAgentInput::DeregisterRequest(deregister_request) => {
                let result = self.bundle_protocol_agent.deregister_request(deregister_request);

                Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, provider_error_handler).await
            },
            BundleProtocolAgentInput::ChangeRegistrationStateRequest(change_registration_state_request) => {
                let result = self.bundle_protocol_agent.change_registration_state_request(change_registration_state_request);

                Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, provider_error_handler).await
            },
            BundleProtocolAgentInput::SendRequest(send_request) => {
                let (result, local_bundle_identifier_indication) = match self.bundle_protocol_agent.send_request(send_request) {
                    Ok(local_bundle_identifier_indication) => (Ok(()), Some(local_bundle_identifier_indication)),
                    Err(bundle_protocol_agent_error) => (Err(bundle_protocol_agent_error), None),
                };

                if let Err(async_bundle_protocol_agent_error) = Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, provider_error_handler).await {
                    return Err(async_bundle_protocol_agent_error);
                }

                let local_bundle_identifier_indication = match local_bundle_identifier_indication {
                    Some(local_bundle_identifier_indication) => local_bundle_identifier_indication,
                    None => return Ok(()),
                };

                match self.user.deliver(local_bundle_identifier_indication).await {
                    Ok(()) => Ok(()),
                    Err(user_error) => Err(AsyncBundleProtocolAgentError::UserError(user_error)),
                }
            },
            BundleProtocolAgentInput::CancelRequest(cancel_request) => {
                let result = self.bundle_protocol_agent.cancel_request(cancel_request);

                Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, provider_error_handler).await
            },
            BundleProtocolAgentInput::PollRequest(poll_request) => {
                let result = self.bundle_protocol_agent.poll_request(poll_request);

                Self::conclude(result, &mut self.bundle_protocol_agent, &mut self.lower, &mut self.user, provider_error_handler).await
            },
        }
    }

    /// RFC 5050 - 5.5 Bundle Expiration
    async fn wait_until(clock: &mut AgentClock, next_expiration: Option<DelayTolerantNetworkingTime>) {
        match next_expiration {
            Some(next_expiration) => clock.wait_until(next_expiration).await,
            None => pending().await,
        }
    }

    /// RFC 5050 - 7.2 Summary of Convergence Layer Services
    async fn receive_bundle<Handler: HandleProviderError<BundleProtocolAgentError, User>>(bundle_protocol_agent: &mut BundleProtocolAgent<'s, Mib, AgentClock, Route>, bundle: &[u8], lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        let result = bundle_protocol_agent.receive(bundle);

        Self::conclude(result, bundle_protocol_agent, lower, user, provider_error_handler).await
    }

    /// RFC 5050 - 5 Bundle Processing
    async fn conclude<Handler: HandleProviderError<BundleProtocolAgentError, User>>(result: Result<(), BundleProtocolAgentError>, bundle_protocol_agent: &mut BundleProtocolAgent<'s, Mib, AgentClock, Route>, lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        if let Err(bundle_protocol_agent_error) = result
            && let Err(unhandled_error) = provider_error_handler.handle(bundle_protocol_agent_error, user).await
        {
            return Err(AsyncBundleProtocolAgentError::from(unhandled_error));
        }

        Self::deliver(bundle_protocol_agent, lower, user, provider_error_handler).await
    }

    /// RFC 5050 - 5 Bundle Processing
    async fn deliver<Handler: HandleProviderError<BundleProtocolAgentError, User>>(bundle_protocol_agent: &mut BundleProtocolAgent<'s, Mib, AgentClock, Route>, lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), AsyncBundleProtocolAgentError<Lower::Error, User::Error>> {
        loop {
            let bundle_protocol_agent_output = match bundle_protocol_agent.poll() {
                Ok(Some(bundle_protocol_agent_output)) => bundle_protocol_agent_output,
                Ok(None) => return Ok(()),
                Err(bundle_protocol_agent_error) => match provider_error_handler.handle(bundle_protocol_agent_error, user).await {
                    Ok(Polling::Continue) => continue,
                    Ok(Polling::Stop) => return Ok(()),
                    Err(unhandled_error) => return Err(AsyncBundleProtocolAgentError::from(unhandled_error)),
                },
            };

            match bundle_protocol_agent_output {
                BundleProtocolAgentOutput::ConvergenceLayerRequest(convergence_layer_request) => {
                    if let Err(lower_error) = lower.deliver(convergence_layer_request).await {
                        return Err(AsyncBundleProtocolAgentError::LowerError(lower_error));
                    }
                },
                BundleProtocolAgentOutput::BundleDeliveryIndication(bundle_delivery_indication) => {
                    if let Err(user_error) = user.deliver(bundle_delivery_indication).await {
                        return Err(AsyncBundleProtocolAgentError::UserError(user_error));
                    }
                },
            }
        }
    }
}

#[cfg(test)]
mod test {
    use core::future::ready;
    use core::pin::pin;

    use ccsds_io_rs::provider_error::PROVIDER_ERRORS_MAXIMUM;
    use ccsds_io_rs::select::Selected2;
    use ccsds_io_rs::select::select2;
    use ccsds_io_rs::test_support::block_on;

    use crate::function::ProcedureError;
    use crate::function::RouteDecision;
    use crate::function::test::CUSTODY_TRANSFER_REQUESTED;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestRouting;
    use crate::function::test::forward_to;
    use crate::function::test::stored_bundle_count;
    use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
    use crate::service::bundle_protocol_agent::AsyncBundleProtocolAgentError;
    use crate::service::bundle_protocol_agent::BundleProtocolAgentError;
    use crate::service::bundle_protocol_agent::BundleProtocolAgentInput;
    use crate::service::bundle_protocol_agent::async_bundle_protocol_agent::AsyncBundleProtocolAgent;
    use crate::service::bundle_protocol_service::DeliveryFailureAction;
    use crate::service::bundle_protocol_service::cancel_request::CancelRequest;
    use crate::service::bundle_protocol_service::deregister_request::DeregisterRequest;
    use crate::service::bundle_protocol_service::local_bundle_identifier_indication::LocalBundleIdentifierIndication;
    use crate::service::bundle_protocol_service::poll_request::PollRequest;
    use crate::service::bundle_protocol_service::register_request::RegisterRequest;
    use crate::service::async_test::TestApplication;
    use crate::service::async_test::TestConvergenceLayer;
    use crate::service::async_test::TestInputs;
    use crate::service::async_test::TestIoError;
    use crate::service::test::activate;
    use crate::service::test::agents;
    use crate::service::test::destination;
    use crate::service::test::send_request;

    #[test]
    fn send_request_delivers_the_bundle_and_returns_the_local_bundle_identifier() {
        agents!(sender, _receiver, forward_to(2));

        let mut async_sender = AsyncBundleProtocolAgent::new(sender.agent, TestConvergenceLayer::new(), TestApplication::new());

        assert_eq!(block_on(async_sender.send_request(send_request(SINGLETON, 100, b"hello"))), Ok(LocalBundleIdentifierIndication::new(0)));
        assert_eq!(async_sender.lower().sent.count, 1);
        assert_eq!(async_sender.lower().sent.neighbors[0], 2);
        assert_eq!(stored_bundle_count(&async_sender.bundle_protocol_agent().state), 0);
    }

    #[test]
    fn receive_delivers_the_bundle_to_the_user() {
        agents!(sender, receiver, forward_to(2));

        sender.agent.send_request(send_request(SINGLETON, 100, b"hello")).unwrap();
        sender.drain();

        let mut async_receiver = AsyncBundleProtocolAgent::new(receiver.agent, TestConvergenceLayer::new(), TestApplication::new());
        let mut buffer = [0u8; 512];

        async_receiver.lower_mut().received.push(&sender.convergence_layer.bundles[0][..sender.convergence_layer.lengths[0]]);

        assert_eq!(block_on(async_receiver.change_registration_state_request(activate())), Ok(()));
        assert_eq!(block_on(async_receiver.receive(&mut buffer)), Ok(()));
        assert_eq!(async_receiver.user().bundles.count, 1);
        assert_eq!(async_receiver.user().bundles.payload(0), b"hello");
    }

    #[test]
    fn poll_request_delivers_a_deferred_bundle() {
        agents!(sender, receiver, forward_to(2));

        sender.agent.send_request(send_request(SINGLETON, 100, b"deferred")).unwrap();
        sender.drain();

        let mut async_receiver = AsyncBundleProtocolAgent::new(receiver.agent, TestConvergenceLayer::new(), TestApplication::new());
        let mut buffer = [0u8; 512];

        async_receiver.lower_mut().received.push(&sender.convergence_layer.bundles[0][..sender.convergence_layer.lengths[0]]);

        assert_eq!(block_on(async_receiver.receive(&mut buffer)), Ok(()));
        assert_eq!(async_receiver.user().bundles.count, 0);
        assert_eq!(block_on(async_receiver.poll_request(PollRequest::new(destination()))), Ok(()));
        assert_eq!(async_receiver.user().bundles.payload(0), b"deferred");
    }

    #[test]
    fn registers_and_deregisters() {
        agents!(_sender, receiver, forward_to(2));

        let mut async_receiver = AsyncBundleProtocolAgent::new(receiver.agent, TestConvergenceLayer::new(), TestApplication::new());

        assert_eq!(block_on(async_receiver.deregister_request(DeregisterRequest::new(destination()))), Ok(()));
        assert_eq!(block_on(async_receiver.change_registration_state_request(activate())), Err(AsyncBundleProtocolAgentError::BundleProtocolAgentError(BundleProtocolAgentError::ProcedureError(ProcedureError::NotRegistered))));
        assert_eq!(block_on(async_receiver.register_request(RegisterRequest::new(DeliveryFailureAction::Abandon, destination()))), Ok(()));
        assert_eq!(block_on(async_receiver.change_registration_state_request(activate())), Ok(()));
    }

    #[test]
    fn cancel_request_deletes_a_contraindicated_bundle() {
        let routing = TestRouting {
            decision: RouteDecision::Contraindicated {
                reason_code: StatusReportReasonCode::NoTimelyContactWithNextNodeOnRoute,
                declare_failure: false,
            },
        };

        agents!(sender, _receiver, routing);

        let mut async_sender = AsyncBundleProtocolAgent::new(sender.agent, TestConvergenceLayer::new(), TestApplication::new());

        assert_eq!(block_on(async_sender.send_request(send_request(SINGLETON, 100, b"cancel"))), Ok(LocalBundleIdentifierIndication::new(0)));
        assert_eq!(stored_bundle_count(&async_sender.bundle_protocol_agent().state), 1);
        assert_eq!(block_on(async_sender.cancel_request(CancelRequest::new(0))), Ok(()));
        assert_eq!(stored_bundle_count(&async_sender.bundle_protocol_agent().state), 0);
        assert_eq!(async_sender.lower().sent.count, 0);
    }

    #[test]
    fn expire_timers_reforwards_after_custody_transfer_timer_expiration() {
        agents!(sender, _receiver, forward_to(2));

        let mut async_sender = AsyncBundleProtocolAgent::new(sender.agent, TestConvergenceLayer::new(), TestApplication::new());

        assert_eq!(block_on(async_sender.send_request(send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 1000, b"custody"))), Ok(LocalBundleIdentifierIndication::new(0)));

        async_sender.bundle_protocol_agent_mut().clock.seconds = 110;

        assert_eq!(block_on(async_sender.expire_timers()), Ok(()));
        assert_eq!(async_sender.lower().sent.count, 2);
    }

    #[test]
    fn input_applies_each_request() {
        agents!(sender, _receiver, forward_to(2));

        let mut async_sender = AsyncBundleProtocolAgent::new(sender.agent, TestConvergenceLayer::new(), TestApplication::new());

        assert_eq!(block_on(async_sender.input(BundleProtocolAgentInput::SendRequest(send_request(SINGLETON, 100, b"hello")))), Ok(()));
        assert_eq!(async_sender.lower().sent.count, 1);
        assert_eq!(async_sender.user().local_bundle_identifiers[0], Some(LocalBundleIdentifierIndication::new(0)));
        assert_eq!(block_on(async_sender.input(BundleProtocolAgentInput::<&[u8]>::RegisterRequest(RegisterRequest::new(DeliveryFailureAction::Defer, destination())))), Ok(()));
        assert_eq!(block_on(async_sender.input(BundleProtocolAgentInput::<&[u8]>::PollRequest(PollRequest::new(destination())))), Ok(()));
        assert_eq!(block_on(async_sender.input(BundleProtocolAgentInput::<&[u8]>::ChangeRegistrationStateRequest(activate()))), Ok(()));
        assert_eq!(block_on(async_sender.input(BundleProtocolAgentInput::<&[u8]>::CancelRequest(CancelRequest::new(0)))), Ok(()));
        assert_eq!(block_on(async_sender.input(BundleProtocolAgentInput::<&[u8]>::DeregisterRequest(DeregisterRequest::new(destination())))), Ok(()));
        assert_eq!(
            block_on(async_sender.input(BundleProtocolAgentInput::<&[u8]>::ChangeRegistrationStateRequest(activate()))),
            Err(AsyncBundleProtocolAgentError::BundleProtocolAgentError(BundleProtocolAgentError::ProcedureError(ProcedureError::NotRegistered)))
        );
    }

    #[test]
    fn returns_lower_and_user_errors() {
        agents!(sender, receiver, forward_to(2));

        sender.agent.send_request(send_request(SINGLETON, 100, b"hello")).unwrap();
        sender.drain();

        let mut async_sender = AsyncBundleProtocolAgent::new(sender.agent, TestConvergenceLayer::new(), TestApplication::new());
        let mut async_receiver = AsyncBundleProtocolAgent::new(receiver.agent, TestConvergenceLayer::new(), TestApplication::new());
        let mut buffer = [0u8; 512];

        async_sender.lower_mut().capacity = 0;

        assert_eq!(block_on(async_sender.send_request(send_request(SINGLETON, 100, b"hello"))), Err(AsyncBundleProtocolAgentError::LowerError(TestIoError::Rejected)));

        async_receiver.lower_mut().received.failing = true;

        assert_eq!(block_on(async_receiver.receive(&mut buffer)), Err(AsyncBundleProtocolAgentError::LowerError(TestIoError::Rejected)));

        async_receiver.lower_mut().received.failing = false;
        async_receiver.lower_mut().received.push(&sender.convergence_layer.bundles[0][..sender.convergence_layer.lengths[0]]);
        async_receiver.user_mut().failing = true;

        assert_eq!(block_on(async_receiver.change_registration_state_request(activate())), Ok(()));
        assert_eq!(block_on(async_receiver.receive(&mut buffer)), Err(AsyncBundleProtocolAgentError::UserError(TestIoError::Rejected)));
    }

    #[test]
    fn run_returns_the_input_error() {
        agents!(sender, _receiver, forward_to(2));

        let mut async_sender = AsyncBundleProtocolAgent::new(sender.agent, TestConvergenceLayer::new(), TestApplication::new());
        let mut inputs = TestInputs::new(Some(BundleProtocolAgentInput::SendRequest(send_request(SINGLETON, 100, b"hello"))), false);
        let mut input_buffer = [0u8; 64];
        let mut bundle_buffer = [0u8; 512];

        assert_eq!(block_on(async_sender.run(&mut inputs, &mut input_buffer, &mut bundle_buffer)), AsyncBundleProtocolAgentError::InputError(TestIoError::Exhausted));
        assert_eq!(async_sender.lower().sent.count, 1);
        assert_eq!(async_sender.user().local_bundle_identifier_count, 1);
    }

    #[test]
    fn run_reforwards_at_the_next_expiration() {
        agents!(sender, _receiver, forward_to(2));

        let mut async_sender = AsyncBundleProtocolAgent::new(sender.agent, TestConvergenceLayer::new(), TestApplication::new());
        let mut inputs = TestInputs::new(Some(BundleProtocolAgentInput::SendRequest(send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 1000, b"custody"))), true);
        let mut input_buffer = [0u8; 64];
        let mut bundle_buffer = [0u8; 512];

        async_sender.lower_mut().capacity = 1;

        assert_eq!(block_on(async_sender.run(&mut inputs, &mut input_buffer, &mut bundle_buffer)), AsyncBundleProtocolAgentError::LowerError(TestIoError::Rejected));
        assert_eq!(async_sender.lower().sent.count, 1);
        assert_eq!(async_sender.bundle_protocol_agent().clock.seconds, 110);
    }

    #[test]
    fn run_delivers_received_bundles() {
        agents!(sender, receiver, forward_to(2));

        sender.agent.send_request(send_request(SINGLETON, 100, b"hello")).unwrap();
        sender.drain();
        receiver.agent.change_registration_state_request(crate::service::test::activate()).unwrap();

        let mut async_receiver = AsyncBundleProtocolAgent::new(receiver.agent, TestConvergenceLayer::new(), TestApplication::new());
        let mut inputs = TestInputs::<BundleProtocolAgentInput<'static, &'static [u8]>>::new(None, true);
        let mut input_buffer = [0u8; 64];
        let mut bundle_buffer = [0u8; 512];

        async_receiver.lower_mut().received.push(&sender.convergence_layer.bundles[0][..sender.convergence_layer.lengths[0]]);
        async_receiver.lower_mut().received.pending_when_empty = false;

        assert_eq!(block_on(async_receiver.run(&mut inputs, &mut input_buffer, &mut bundle_buffer)), AsyncBundleProtocolAgentError::LowerError(TestIoError::Exhausted));
        assert_eq!(async_receiver.user().bundles.payload(0), b"hello");
    }

    #[test]
    fn run_delivers_bundle_protocol_agent_errors_and_continues() {
        agents!(sender, _receiver, forward_to(2));

        let mut async_sender = AsyncBundleProtocolAgent::new(sender.agent, TestConvergenceLayer::new(), TestApplication::new());
        let mut inputs = TestInputs::new(Some(BundleProtocolAgentInput::ChangeRegistrationStateRequest(activate())), false);

        inputs.inputs[1] = Some(BundleProtocolAgentInput::SendRequest(send_request(SINGLETON, 100, b"hello")));

        assert_eq!(block_on(async_sender.run(&mut inputs, &mut [0; 64], &mut [0; 512])), AsyncBundleProtocolAgentError::InputError(TestIoError::Exhausted));
        assert_eq!(async_sender.user().provider_errors, 1);
        assert_eq!(async_sender.lower().sent.count, 1);

        let mut inputs = TestInputs::new(Some(BundleProtocolAgentInput::ChangeRegistrationStateRequest(activate())), false);

        async_sender.user_mut().failing = true;

        assert_eq!(block_on(async_sender.run(&mut inputs, &mut [0; 64], &mut [0; 512])), AsyncBundleProtocolAgentError::UserError(TestIoError::Rejected));
    }

    #[test]
    fn run_waits_for_another_event_when_an_expiration_keeps_failing() {
        agents!(sender, _receiver, forward_to(2));

        let mut async_sender = AsyncBundleProtocolAgent::new(sender.agent, TestConvergenceLayer::new(), TestApplication::new());
        let mut inputs = TestInputs::<BundleProtocolAgentInput<'static, &'static [u8]>>::new(None, true);
        let mut input_buffer = [0u8; 64];
        let mut bundle_buffer = [0u8; 512];

        assert_eq!(block_on(async_sender.send_request(send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 1000, b"custody"))), Ok(LocalBundleIdentifierIndication::new(0)));

        async_sender.bundle_protocol_agent_mut().state.stored_bundles[0].length = 1;

        {
            let run = pin!(async_sender.run(&mut inputs, &mut input_buffer, &mut bundle_buffer));

            assert!(matches!(block_on(select2(run, pin!(ready(())))), Selected2::Second(())));
        }

        assert_eq!(async_sender.user().provider_errors, PROVIDER_ERRORS_MAXIMUM);
    }

    #[test]
    fn exposes_the_bundle_protocol_agent_lower_and_user() {
        agents!(sender, _receiver, forward_to(2));

        let mut async_sender = AsyncBundleProtocolAgent::new(sender.agent, TestConvergenceLayer::new(), TestApplication::new());

        async_sender.bundle_protocol_agent_mut().clock.seconds = 20;
        async_sender.lower_mut().capacity = 4;
        async_sender.user_mut().failing = true;

        assert_eq!(async_sender.bundle_protocol_agent().clock.seconds, 20);
        assert_eq!(async_sender.lower().capacity, 4);
        assert!(async_sender.user().failing);
    }
}
