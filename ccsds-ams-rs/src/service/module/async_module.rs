use core::future::pending;
use core::pin::pin;
use core::time::Duration;

use ccsds_io_rs::alarm::Alarm;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::provider_error::DeliverProviderErrors;
use ccsds_io_rs::provider_error::FailedExpiration;
use ccsds_io_rs::provider_error::HandleProviderError;
use ccsds_io_rs::provider_error::Polling;
use ccsds_io_rs::provider_error::ReturnProviderErrors;
use ccsds_io_rs::receive::Receive;
use ccsds_io_rs::select::Selected4;
use ccsds_io_rs::select::select4;

pub use crate::service::module::AsyncModuleError;
pub use crate::service::module::ModuleInput;
pub use crate::service::module::module::Module;

use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::service::asynchronous_message_service::Indication;
use crate::service::asynchronous_message_service::announce_request::AnnounceRequest;
use crate::service::asynchronous_message_service::assert_invitation_request::AssertInvitationRequest;
use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
use crate::service::asynchronous_message_service::cancel_invitation_request::CancelInvitationRequest;
use crate::service::asynchronous_message_service::cancel_subscription_request::CancelSubscriptionRequest;
use crate::service::asynchronous_message_service::publish_request::PublishRequest;
use crate::service::asynchronous_message_service::query_request::QueryRequest;
use crate::service::asynchronous_message_service::register_request::RegisterRequest;
use crate::service::asynchronous_message_service::reply_request::ReplyRequest;
use crate::service::asynchronous_message_service::send_request::SendRequest;
use crate::service::asynchronous_message_service::unregister_request::UnregisterRequest;
use crate::service::module::Clock;
use crate::service::module::ModuleError;
use crate::service::module::module::ModuleOutput;
use crate::service::module::module::ModuleOutputs;
use crate::service::transport_service::transport_indication::TransportIndication;
use crate::service::transport_service::transport_request::TransportRequest;

/// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
enum Event<'b, Address> {
    ModuleInput(ModuleInput<'b, &'b [u8]>),
    TransportIndication(TransportIndication<'b, Address>),
    MetaAmsTransportIndication(TransportIndication<'b, Address>),
    Expiration,
}

/// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
pub struct AsyncModule<'s, ManagementInformationBase, ModuleClock, Address, Lower, MetaAmsLower, User> {
    module: Module<'s, ManagementInformationBase, ModuleClock, Address>,
    lower: Lower,
    meta_ams_lower: MetaAmsLower,
    user: User,
}

impl<'s, ManagementInformationBase, ModuleClock, Address, Lower, MetaAmsLower, User> AsyncModule<'s, ManagementInformationBase, ModuleClock, Address, Lower, MetaAmsLower, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock + Alarm<Instant = Duration>,
    Address: Clone + PartialEq,
    Lower: for<'a> Deliver<TransportRequest<'a, Address>> + for<'b> Receive<Item<'b> = TransportIndication<'b, Address>>,
    MetaAmsLower: for<'a> Deliver<TransportRequest<'a, Address>> + for<'b> Receive<Item<'b> = TransportIndication<'b, Address>>,
    User: for<'a> Deliver<Indication<'a>>,
{
    /// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
    pub fn new(module: Module<'s, ManagementInformationBase, ModuleClock, Address>, lower: Lower, meta_ams_lower: MetaAmsLower, user: User) -> Self {
        Self {
            module,
            lower,
            meta_ams_lower,
            user,
        }
    }

    pub fn module(&self) -> &Module<'s, ManagementInformationBase, ModuleClock, Address> {
        &self.module
    }

    pub fn module_mut(&mut self) -> &mut Module<'s, ManagementInformationBase, ModuleClock, Address> {
        &mut self.module
    }

    pub fn lower(&self) -> &Lower {
        &self.lower
    }

    pub fn lower_mut(&mut self) -> &mut Lower {
        &mut self.lower
    }

    pub fn meta_ams_lower(&self) -> &MetaAmsLower {
        &self.meta_ams_lower
    }

    pub fn meta_ams_lower_mut(&mut self) -> &mut MetaAmsLower {
        &mut self.meta_ams_lower
    }

    pub fn user(&self) -> &User {
        &self.user
    }

    pub fn user_mut(&mut self) -> &mut User {
        &mut self.user
    }

    /// CCSDS 735.1-B-1 - 4.2.5 Module Registration
    pub async fn register_request(&mut self, register_request: RegisterRequest<'_>) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.register_request(register_request);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.2.6 Unregistration
    pub async fn unregister_request(&mut self, unregister_request: UnregisterRequest) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.unregister_request(unregister_request);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.2.12 Invitation Assertion
    pub async fn assert_invitation_request(&mut self, assert_invitation_request: AssertInvitationRequest) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.assert_invitation_request(assert_invitation_request);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.2.13 Invitation Cancellation
    pub async fn cancel_invitation_request(&mut self, cancel_invitation_request: CancelInvitationRequest) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.cancel_invitation_request(cancel_invitation_request);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.2.10 Subscription Assertion
    pub async fn assert_subscription_request(&mut self, assert_subscription_request: AssertSubscriptionRequest) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.assert_subscription_request(assert_subscription_request);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.2.11 Subscription Cancellation
    pub async fn cancel_subscription_request(&mut self, cancel_subscription_request: CancelSubscriptionRequest) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.cancel_subscription_request(cancel_subscription_request);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.3.2 Publish
    pub async fn publish_request<ApplicationData: AsRef<[u8]>>(&mut self, publish_request: PublishRequest<ApplicationData>) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.publish_request(publish_request);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.3.4 Send
    pub async fn send_request<ApplicationData: AsRef<[u8]>>(&mut self, send_request: SendRequest<ApplicationData>) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.send_request(send_request);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    pub async fn query_request<ApplicationData: AsRef<[u8]>>(&mut self, query_request: QueryRequest<ApplicationData>) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.query_request(query_request);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.3.6 Reply
    pub async fn reply_request<ApplicationData: AsRef<[u8]>>(&mut self, reply_request: ReplyRequest<ApplicationData>) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.reply_request(reply_request);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.3.7 Announce
    pub async fn announce_request<ApplicationData: AsRef<[u8]>>(&mut self, announce_request: AnnounceRequest<ApplicationData>) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.announce_request(announce_request);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.3.8 Receive
    pub async fn transport_indication(&mut self, buffer: &mut [u8]) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let transport_indication = match self.lower.receive(buffer).await {
            Ok(transport_indication) => transport_indication,
            Err(lower_error) => return Err(AsyncModuleError::LowerError(lower_error)),
        };

        Self::deliver_indication(&mut self.module, transport_indication, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub async fn meta_ams_transport_indication(&mut self, buffer: &mut [u8]) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let transport_indication = match self.meta_ams_lower.receive(buffer).await {
            Ok(transport_indication) => transport_indication,
            Err(meta_ams_lower_error) => return Err(AsyncModuleError::MetaAmsLowerError(meta_ams_lower_error)),
        };

        let module_outputs = self.module.meta_ams_transport_indication(transport_indication);

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    pub async fn expire_timers(&mut self) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let module_outputs = self.module.expire_timers();

        Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 3.1.1 Summary of Primitives
    pub async fn input<ApplicationData: AsRef<[u8]>>(&mut self, module_input: ModuleInput<'_, ApplicationData>) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        self.apply(module_input, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
    pub async fn run<Inputs>(&mut self, inputs: &mut Inputs, input_buffer: &mut [u8], transport_buffer: &mut [u8], meta_ams_transport_buffer: &mut [u8]) -> AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error, Inputs::Error>
    where
        Inputs: for<'b> Receive<Item<'b> = ModuleInput<'b, &'b [u8]>>,
        User: Deliver<ModuleError<ManagementInformationBase::Error>>,
    {
        let mut failed_expiration = FailedExpiration::new();

        loop {
            let next_expiration = self.module.next_expiration();
            let awaited_expiration = failed_expiration.awaited(next_expiration);
            let mut deliver_provider_errors = DeliverProviderErrors::new();

            let event = {
                let module_input = pin!(inputs.receive(&mut *input_buffer));
                let transport_indication = pin!(self.lower.receive(&mut *transport_buffer));
                let meta_ams_transport_indication = pin!(self.meta_ams_lower.receive(&mut *meta_ams_transport_buffer));
                let expiration = pin!(Self::wait_until(&mut self.module.clock, awaited_expiration));

                match select4(module_input, transport_indication, meta_ams_transport_indication, expiration).await {
                    Selected4::First(Ok(module_input)) => Event::ModuleInput(module_input),
                    Selected4::First(Err(input_error)) => return AsyncModuleError::InputError(input_error),
                    Selected4::Second(Ok(transport_indication)) => Event::TransportIndication(transport_indication),
                    Selected4::Second(Err(lower_error)) => return AsyncModuleError::LowerError(lower_error),
                    Selected4::Third(Ok(transport_indication)) => Event::MetaAmsTransportIndication(transport_indication),
                    Selected4::Third(Err(meta_ams_lower_error)) => return AsyncModuleError::MetaAmsLowerError(meta_ams_lower_error),
                    Selected4::Fourth(()) => Event::Expiration,
                }
            };

            let is_expiration = matches!(event, Event::Expiration);

            let result = match event {
                Event::ModuleInput(module_input) => self.apply(module_input, &mut deliver_provider_errors).await,
                Event::TransportIndication(transport_indication) => Self::deliver_indication(&mut self.module, transport_indication, &mut self.user, &mut deliver_provider_errors).await,
                Event::MetaAmsTransportIndication(transport_indication) => {
                    let module_outputs = self.module.meta_ams_transport_indication(transport_indication);

                    Self::deliver(module_outputs, &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut deliver_provider_errors).await
                },
                Event::Expiration => Self::deliver(self.module.expire_timers(), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, &mut deliver_provider_errors).await,
            };

            if let Err(async_module_error) = result {
                return match async_module_error {
                    AsyncModuleError::ModuleError(module_error) => AsyncModuleError::ModuleError(module_error),
                    AsyncModuleError::LowerError(lower_error) => AsyncModuleError::LowerError(lower_error),
                    AsyncModuleError::MetaAmsLowerError(meta_ams_lower_error) => AsyncModuleError::MetaAmsLowerError(meta_ams_lower_error),
                    AsyncModuleError::UserError(user_error) => AsyncModuleError::UserError(user_error),
                };
            }

            if !is_expiration {
                failed_expiration.reset();
            } else if deliver_provider_errors.count() > 0 {
                failed_expiration.record(next_expiration);
            }
        }
    }

    /// CCSDS 735.1-B-1 - 3.1.1 Summary of Primitives
    async fn apply<ApplicationData: AsRef<[u8]>, Handler: HandleProviderError<ModuleError<ManagementInformationBase::Error>, User>>(&mut self, module_input: ModuleInput<'_, ApplicationData>, provider_error_handler: &mut Handler) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        match module_input {
            ModuleInput::RegisterRequest(register_request) => Self::deliver(self.module.register_request(register_request), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, provider_error_handler).await,
            ModuleInput::UnregisterRequest(unregister_request) => Self::deliver(self.module.unregister_request(unregister_request), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, provider_error_handler).await,
            ModuleInput::AssertInvitationRequest(assert_invitation_request) => Self::deliver(self.module.assert_invitation_request(assert_invitation_request), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, provider_error_handler).await,
            ModuleInput::CancelInvitationRequest(cancel_invitation_request) => Self::deliver(self.module.cancel_invitation_request(cancel_invitation_request), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, provider_error_handler).await,
            ModuleInput::AssertSubscriptionRequest(assert_subscription_request) => Self::deliver(self.module.assert_subscription_request(assert_subscription_request), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, provider_error_handler).await,
            ModuleInput::CancelSubscriptionRequest(cancel_subscription_request) => Self::deliver(self.module.cancel_subscription_request(cancel_subscription_request), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, provider_error_handler).await,
            ModuleInput::PublishRequest(publish_request) => Self::deliver(self.module.publish_request(publish_request), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, provider_error_handler).await,
            ModuleInput::SendRequest(send_request) => Self::deliver(self.module.send_request(send_request), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, provider_error_handler).await,
            ModuleInput::QueryRequest(query_request) => Self::deliver(self.module.query_request(query_request), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, provider_error_handler).await,
            ModuleInput::ReplyRequest(reply_request) => Self::deliver(self.module.reply_request(reply_request), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, provider_error_handler).await,
            ModuleInput::AnnounceRequest(announce_request) => Self::deliver(self.module.announce_request(announce_request), &mut self.lower, &mut self.meta_ams_lower, &mut self.user, provider_error_handler).await,
        }
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    async fn wait_until(clock: &mut ModuleClock, next_expiration: Option<Duration>) {
        match next_expiration {
            Some(next_expiration) => clock.wait_until(next_expiration).await,
            None => pending().await,
        }
    }

    /// CCSDS 735.1-B-1 - 4.3.8 Receive
    async fn deliver_indication<Handler: HandleProviderError<ModuleError<ManagementInformationBase::Error>, User>>(module: &mut Module<'s, ManagementInformationBase, ModuleClock, Address>, transport_indication: TransportIndication<'_, Address>, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        let indication = match module.transport_indication(transport_indication) {
            Ok(Some(indication)) => indication,
            Ok(None) => return Ok(()),
            Err(module_error) => match provider_error_handler.handle(module_error, user).await {
                Ok(_) => return Ok(()),
                Err(unhandled_error) => return Err(AsyncModuleError::from(unhandled_error)),
            },
        };

        match user.deliver(indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(AsyncModuleError::UserError(user_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    async fn deliver<ApplicationData: AsRef<[u8]>, Handler: HandleProviderError<ModuleError<ManagementInformationBase::Error>, User>>(mut module_outputs: ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData>, lower: &mut Lower, meta_ams_lower: &mut MetaAmsLower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), AsyncModuleError<ManagementInformationBase::Error, Lower::Error, MetaAmsLower::Error, User::Error>> {
        loop {
            let module_output = match module_outputs.poll() {
                Ok(Some(module_output)) => module_output,
                Ok(None) => return Ok(()),
                Err(module_error) => match provider_error_handler.handle(module_error, user).await {
                    Ok(Polling::Continue) => continue,
                    Ok(Polling::Stop) => return Ok(()),
                    Err(unhandled_error) => return Err(AsyncModuleError::from(unhandled_error)),
                },
            };

            let transmitted = match module_output {
                ModuleOutput::TransportRequest(transport_request) => lower.deliver(transport_request).await.is_ok(),
                ModuleOutput::MetaAmsTransportRequest(transport_request) => meta_ams_lower.deliver(transport_request).await.is_ok(),
                ModuleOutput::Indication(indication) => {
                    if let Err(user_error) = user.deliver(indication).await {
                        return Err(AsyncModuleError::UserError(user_error));
                    }

                    true
                },
            };

            if !transmitted {
                let fault_indication = module_outputs.transmission_failed();

                if let Err(user_error) = user.deliver(Indication::FaultIndication(fault_indication)).await {
                    return Err(AsyncModuleError::UserError(user_error));
                }
            }
        }
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use ccsds_io_rs::test_support::block_on;

    use crate::function::Outbox;
    use crate::function::meta_ams_module_state::RegistrationState;
    use crate::function::module_state::ModuleStateError;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestMessage;
    use crate::function::test::VENTURE_NUMBER;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::query_request::QueryRequest;
    use crate::service::asynchronous_message_service::register_request::RegisterRequest;
    use crate::service::asynchronous_message_service::send_request::SendRequest;
    use crate::service::module::AsyncModuleError;
    use crate::service::module::Clock;
    use crate::service::module::ModuleError;
    use crate::service::module::ModuleInput;
    use crate::service::module::async_module::AsyncModule;
    use crate::service::test::CONFIGURATION_SERVER_ADDRESS;
    use crate::service::test::PROVIDER_ERRORS_CAPACITY;
    use crate::service::test::Pools;
    use crate::service::test::RecordingUser;
    use crate::service::test::TestClock;
    use crate::service::test::TestInputs;
    use crate::service::test::TestIoError;
    use crate::service::test::TestTransport;

    type TestAsyncModule<'s> = AsyncModule<'s, TestManagementInformationBase, TestClock, u32, TestTransport, TestTransport, RecordingUser>;

    fn async_module(pools: &mut Pools, module_number: u8) -> TestAsyncModule<'_> {
        AsyncModule::new(pools.module(module_number, false), TestTransport::new(20 + u32::from(module_number)), TestTransport::new(20 + u32::from(module_number)), RecordingUser::default())
    }

    fn querying_pools() -> Pools {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_invitations[0] = Some(noted_assertion(2, 0));

        pools
    }

    fn query_request(context: u32, timeout: Option<Duration>) -> QueryRequest<&'static [u8]> {
        QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None, timeout, context).unwrap()
    }

    #[test]
    fn delivers_transport_requests() {
        let mut pools = querying_pools();
        let mut async_module = async_module(&mut pools, 1);

        assert_eq!(block_on(async_module.query_request(query_request(7, None))), Ok(()));
        assert_eq!(async_module.lower().sent.count(), 1);
        assert_eq!(async_module.lower().sent.message(0).destination, 200);
    }

    #[test]
    fn delivers_meta_ams_transport_requests() {
        let mut pools = Pools::new();
        let mut async_module = async_module(&mut pools, 1);
        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, None, None).unwrap();

        assert_eq!(block_on(async_module.register_request(register_request)), Ok(()));
        assert_eq!(async_module.meta_ams_lower().sent.count(), 1);
        assert_eq!(async_module.meta_ams_lower().sent.message(0).destination, CONFIGURATION_SERVER_ADDRESS);
        assert_eq!(async_module.module().meta_ams_module_state.registration_state, RegistrationState::LocatingRegistrar);
    }

    #[test]
    fn reports_failed_transmission() {
        let mut pools = querying_pools();
        let mut async_module = async_module(&mut pools, 1);

        async_module.lower_mut().sent.failing = true;

        assert_eq!(block_on(async_module.query_request(query_request(7, None))), Ok(()));
        assert_eq!(async_module.user().faults[0], Some(FaultExpression::TransmissionFailed));

        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, None, None).unwrap();

        async_module.meta_ams_lower_mut().sent.failing = true;

        assert_eq!(block_on(async_module.register_request(register_request)), Ok(()));
        assert_eq!(async_module.user().faults[1], Some(FaultExpression::TransmissionFailed));
    }

    #[test]
    fn passes_through_module_errors() {
        let mut pools = querying_pools();
        let mut async_module = async_module(&mut pools, 1);

        assert_eq!(block_on(async_module.query_request(query_request(1, None))), Ok(()));
        assert_eq!(block_on(async_module.query_request(query_request(2, None))), Ok(()));
        assert_eq!(block_on(async_module.query_request(query_request(3, None))), Err(AsyncModuleError::ModuleError(ModuleError::ModuleStateError(ModuleStateError::PoolFull))));
    }

    #[test]
    fn passes_through_user_errors() {
        let mut pools = querying_pools();
        let mut async_module = async_module(&mut pools, 1);

        async_module.lower_mut().sent.failing = true;
        async_module.user_mut().failing = true;

        assert_eq!(block_on(async_module.query_request(query_request(7, None))), Err(AsyncModuleError::UserError(TestIoError::Rejected)));
    }

    #[test]
    fn delivers_received_indications() {
        let mut first_pools = Pools::new();
        let mut second_pools = Pools::new();

        first_pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        first_pools.noted_invitations[0] = Some(noted_assertion(2, 0));
        second_pools.noted_modules[0] = Some(noted_module(0, 1, 3));
        second_pools.noted_invitations[0] = Some(noted_assertion(1, 0));

        let mut first_async_module = async_module(&mut first_pools, 1);
        let mut second_async_module = async_module(&mut second_pools, 2);
        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 2, Some(&[1u8, 2][..]), Some(3)).unwrap();
        let mut buffer = [0u8; 256];

        assert_eq!(block_on(first_async_module.send_request(send_request)), Ok(()));

        let message = first_async_module.lower().sent.message(0);

        second_async_module.lower_mut().push(&message.meta_ams_protocol_data_unit[..message.length], 100);

        assert_eq!(block_on(second_async_module.transport_indication(&mut buffer)), Ok(()));
        assert_eq!(second_async_module.user().message_count, 1);
        assert_eq!(second_async_module.user().context, 3);

        second_async_module.lower_mut().receive_failing = true;

        assert_eq!(block_on(second_async_module.transport_indication(&mut buffer)), Err(AsyncModuleError::LowerError(TestIoError::Rejected)));
    }

    #[test]
    fn delivers_received_meta_ams_outputs() {
        let mut pools = Pools::new();
        let mut async_module = async_module(&mut pools, 1);
        let you_are_dead = TestMessage::new(MetaAmsProtocolDataUnitType::YouAreDead, VENTURE_NUMBER, 0, 0, 0, &[]);
        let mut buffer = [0u8; 256];

        async_module.module_mut().meta_ams_module_state.registrar_address = Some(20);
        async_module.module_mut().meta_ams_module_state.registration_state = RegistrationState::Registered;
        async_module.meta_ams_lower_mut().push(&you_are_dead.buffer[..you_are_dead.length], 20);

        assert_eq!(block_on(async_module.meta_ams_transport_indication(&mut buffer)), Ok(()));
        assert_eq!(async_module.user().module_is_dead_count, 1);

        async_module.meta_ams_lower_mut().receive_failing = true;

        assert_eq!(block_on(async_module.meta_ams_transport_indication(&mut buffer)), Err(AsyncModuleError::MetaAmsLowerError(TestIoError::Rejected)));
    }

    #[test]
    fn expires_timers() {
        let mut pools = querying_pools();
        let mut async_module = async_module(&mut pools, 1);

        assert_eq!(block_on(async_module.query_request(query_request(7, Some(Duration::from_secs(5))))), Ok(()));

        async_module.module_mut().clock.now = Duration::from_secs(5);

        assert_eq!(block_on(async_module.expire_timers()), Ok(()));
        assert_eq!(async_module.user().faults[0], Some(FaultExpression::QueryTimedOut { context: 7 }));
    }

    #[test]
    fn applies_each_input() {
        let mut pools = querying_pools();
        let mut async_module = async_module(&mut pools, 1);

        assert_eq!(block_on(async_module.input(ModuleInput::QueryRequest(query_request(7, None)))), Ok(()));
        assert_eq!(async_module.lower().sent.count(), 1);

        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, None, None).unwrap();

        assert_eq!(block_on(async_module.input(ModuleInput::<&[u8]>::RegisterRequest(register_request))), Ok(()));
        assert_eq!(async_module.meta_ams_lower().sent.count(), 1);
    }

    #[test]
    fn runs_until_input_error() {
        let mut pools = querying_pools();
        let mut async_module = async_module(&mut pools, 1);
        let mut inputs = TestInputs::new(Some(ModuleInput::QueryRequest(query_request(7, None))), false);
        let mut input_buffer = [0u8; 16];
        let mut transport_buffer = [0u8; 256];
        let mut meta_ams_transport_buffer = [0u8; 256];

        assert_eq!(block_on(async_module.run(&mut inputs, &mut input_buffer, &mut transport_buffer, &mut meta_ams_transport_buffer)), AsyncModuleError::InputError(TestIoError::Exhausted));
        assert_eq!(async_module.lower().sent.count(), 1);
    }

    #[test]
    fn runs_until_lower_error() {
        let mut pools = Pools::new();
        let mut async_module = async_module(&mut pools, 1);
        let mut inputs = TestInputs::<ModuleInput<'static, &'static [u8]>>::new(None, true);
        let mut input_buffer = [0u8; 16];
        let mut transport_buffer = [0u8; 256];
        let mut meta_ams_transport_buffer = [0u8; 256];

        async_module.lower_mut().receive_failing = true;

        assert_eq!(block_on(async_module.run(&mut inputs, &mut input_buffer, &mut transport_buffer, &mut meta_ams_transport_buffer)), AsyncModuleError::LowerError(TestIoError::Rejected));

        async_module.lower_mut().receive_failing = false;
        async_module.meta_ams_lower_mut().receive_failing = true;

        assert_eq!(block_on(async_module.run(&mut inputs, &mut input_buffer, &mut transport_buffer, &mut meta_ams_transport_buffer)), AsyncModuleError::MetaAmsLowerError(TestIoError::Rejected));
    }

    #[test]
    fn runs_expirations() {
        let mut pools = querying_pools();
        let mut async_module = async_module(&mut pools, 1);
        let mut inputs = TestInputs::new(Some(ModuleInput::QueryRequest(query_request(7, Some(Duration::from_secs(5))))), true);
        let mut input_buffer = [0u8; 16];
        let mut transport_buffer = [0u8; 256];
        let mut meta_ams_transport_buffer = [0u8; 256];

        async_module.user_mut().failing = true;

        assert_eq!(block_on(async_module.run(&mut inputs, &mut input_buffer, &mut transport_buffer, &mut meta_ams_transport_buffer)), AsyncModuleError::UserError(TestIoError::Rejected));
        assert_eq!(async_module.module().clock.now(), Duration::from_secs(5));
        assert!(!async_module.module().module_state.is_pending_query(7));
    }

    #[test]
    fn delivers_module_errors_while_running() {
        let mut pools = querying_pools();
        let mut async_module = async_module(&mut pools, 1);

        assert_eq!(block_on(async_module.query_request(query_request(1, None))), Ok(()));
        assert_eq!(block_on(async_module.query_request(query_request(2, None))), Ok(()));

        let mut inputs = TestInputs::new(Some(ModuleInput::QueryRequest(query_request(3, None))), false);
        let (mut input_buffer, mut transport_buffer, mut meta_ams_transport_buffer) = ([0u8; 16], [0u8; 256], [0u8; 256]);

        assert_eq!(block_on(async_module.run(&mut inputs, &mut input_buffer, &mut transport_buffer, &mut meta_ams_transport_buffer)), AsyncModuleError::InputError(TestIoError::Exhausted));
        assert_eq!(async_module.user().provider_errors, 1);

        let mut inputs = TestInputs::new(Some(ModuleInput::QueryRequest(query_request(3, None))), false);

        async_module.user_mut().failing = true;

        assert_eq!(block_on(async_module.run(&mut inputs, &mut input_buffer, &mut transport_buffer, &mut meta_ams_transport_buffer)), AsyncModuleError::UserError(TestIoError::Rejected));
    }

    #[test]
    fn delivers_the_error_of_each_expiration_while_running() {
        let mut pools = Pools::new();
        let mut async_module = async_module(&mut pools, 1);
        let mut inputs = TestInputs::<ModuleInput<'static, &'static [u8]>>::new(None, true);
        let (mut input_buffer, mut transport_buffer, mut meta_ams_transport_buffer) = ([0u8; 16], [0u8; 256], [0u8; 256]);
        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, None, None).unwrap();

        assert_eq!(block_on(async_module.register_request(register_request)), Ok(()));

        async_module.module_mut().outbox = Outbox::new(&mut [], &mut [], &mut []);

        assert_eq!(block_on(async_module.run(&mut inputs, &mut input_buffer, &mut transport_buffer, &mut meta_ams_transport_buffer)), AsyncModuleError::UserError(TestIoError::Rejected));
        assert_eq!(async_module.user().provider_errors, PROVIDER_ERRORS_CAPACITY);
        assert!(async_module.module().clock.now > Duration::ZERO);
    }

    #[test]
    fn exposes_accessors() {
        let mut pools = Pools::new();
        let mut async_module = async_module(&mut pools, 1);

        async_module.module_mut().clock.now = Duration::from_secs(1);
        async_module.lower_mut().sent.failing = true;
        async_module.meta_ams_lower_mut().sent.failing = true;
        async_module.user_mut().failing = true;

        assert_eq!(async_module.module().clock.now, Duration::from_secs(1));
        assert!(async_module.lower().sent.failing);
        assert!(async_module.meta_ams_lower().sent.failing);
        assert!(async_module.user().failing);
    }
}
