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
use ccsds_io_rs::select::Selected3;
use ccsds_io_rs::select::select3;

pub use crate::service::delay_tolerant_payload_conditioning_entity::AsyncDelayTolerantPayloadConditioningEntityError;
pub use crate::service::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityInput;
pub use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntity;

use crate::function::delay_tolerant_payload_conditioning::ElisionFunction;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::service::bundle_protocol_agent::Clock;
use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
use crate::service::bundle_protocol_service::send_request;
use crate::service::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityError;
use crate::service::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityOutput;
use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityOutputs;
use crate::service::delay_tolerant_payload_conditioning_service::UserApplicationIndication;
use crate::service::delay_tolerant_payload_conditioning_service::fault_indication::FaultIndication;
use crate::service::delay_tolerant_payload_conditioning_service::item_indication::ItemIndication;
use crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest;
use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;

/// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
enum Event<'b> {
    DelayTolerantPayloadConditioningEntityInput(DelayTolerantPayloadConditioningEntityInput<'b, &'b [u8]>),
    BundleDeliveryIndication(BundleDeliveryIndication<'b, &'b [u8]>),
    Expiration,
}

/// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
pub struct AsyncDelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision, Lower, User> {
    delay_tolerant_payload_conditioning_entity: DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision>,
    lower: Lower,
    user: User,
}

impl<'s, EntityClock, Elision, Lower, User> AsyncDelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision, Lower, User>
where
    EntityClock: Clock + Alarm<Instant = DelayTolerantNetworkingTime>,
    Elision: ElisionFunction,
    Lower: for<'a> Deliver<send_request::SendRequest<'a, &'a [u8]>> + for<'b> Receive<Item<'b> = BundleDeliveryIndication<'b, &'b [u8]>>,
    User: for<'a> Deliver<UserApplicationIndication<ItemIndication<'a, &'a [u8]>>> + Deliver<FaultIndication>,
{
    /// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
    pub fn new(delay_tolerant_payload_conditioning_entity: DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision>, lower: Lower, user: User) -> Self {
        Self {
            delay_tolerant_payload_conditioning_entity,
            lower,
            user,
        }
    }

    pub fn delay_tolerant_payload_conditioning_entity(&self) -> &DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision> {
        &self.delay_tolerant_payload_conditioning_entity
    }

    pub fn delay_tolerant_payload_conditioning_entity_mut(&mut self) -> &mut DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision> {
        &mut self.delay_tolerant_payload_conditioning_entity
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

    /// CCSDS 734.2-B-1 - E3.2.1 Register
    pub async fn register_request(&mut self, register_request: RegisterRequest) -> Result<(), AsyncDelayTolerantPayloadConditioningEntityError<Lower::Error, User::Error>> {
        let fault_indication = match self.delay_tolerant_payload_conditioning_entity.register_request(register_request) {
            Ok(()) => return Ok(()),
            Err(fault_indication) => fault_indication,
        };

        match self.user.deliver(fault_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(AsyncDelayTolerantPayloadConditioningEntityError::UserError(user_error)),
        }
    }

    /// CCSDS 734.2-B-1 - E3.3 Transmission Procedures
    pub async fn send_request<ApplicationDataItem: AsRef<[u8]>>(&mut self, send_request: SendRequest<'_, ApplicationDataItem>) -> Result<(), AsyncDelayTolerantPayloadConditioningEntityError<Lower::Error, User::Error>> {
        let delay_tolerant_payload_conditioning_entity_outputs = self.delay_tolerant_payload_conditioning_entity.send_request(send_request);

        Self::deliver(delay_tolerant_payload_conditioning_entity_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 734.2-B-1 - E3.8 Reception Procedures
    pub async fn bundle_delivery_indication(&mut self, buffer: &mut [u8]) -> Result<(), AsyncDelayTolerantPayloadConditioningEntityError<Lower::Error, User::Error>> {
        let bundle_delivery_indication = match self.lower.receive(buffer).await {
            Ok(bundle_delivery_indication) => bundle_delivery_indication,
            Err(lower_error) => return Err(AsyncDelayTolerantPayloadConditioningEntityError::LowerError(lower_error)),
        };

        let delay_tolerant_payload_conditioning_entity_outputs = self.delay_tolerant_payload_conditioning_entity.bundle_delivery_indication(bundle_delivery_indication);

        Self::deliver(delay_tolerant_payload_conditioning_entity_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 734.2-B-1 - E3.6 Payload Time Limit Check
    pub async fn expire_timers(&mut self) -> Result<(), AsyncDelayTolerantPayloadConditioningEntityError<Lower::Error, User::Error>> {
        let delay_tolerant_payload_conditioning_entity_outputs = self.delay_tolerant_payload_conditioning_entity.expire_timers();

        Self::deliver(delay_tolerant_payload_conditioning_entity_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
    pub async fn input<ApplicationDataItem: AsRef<[u8]>>(&mut self, delay_tolerant_payload_conditioning_entity_input: DelayTolerantPayloadConditioningEntityInput<'_, ApplicationDataItem>) -> Result<(), AsyncDelayTolerantPayloadConditioningEntityError<Lower::Error, User::Error>> {
        self.apply(delay_tolerant_payload_conditioning_entity_input, &mut ReturnProviderErrors).await
    }

    /// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
    pub async fn run<Inputs>(&mut self, inputs: &mut Inputs, input_buffer: &mut [u8], bundle_delivery_indication_buffer: &mut [u8]) -> AsyncDelayTolerantPayloadConditioningEntityError<Lower::Error, User::Error, Inputs::Error>
    where
        Inputs: for<'b> Receive<Item<'b> = DelayTolerantPayloadConditioningEntityInput<'b, &'b [u8]>>,
        User: Deliver<DelayTolerantPayloadConditioningEntityError>,
    {
        let mut failed_expiration = FailedExpiration::new();

        loop {
            let next_expiration = self.delay_tolerant_payload_conditioning_entity.next_expiration();
            let awaited_expiration = failed_expiration.awaited(next_expiration);
            let mut deliver_provider_errors = DeliverProviderErrors::new();

            let event = {
                let delay_tolerant_payload_conditioning_entity_input = pin!(inputs.receive(&mut *input_buffer));
                let bundle_delivery_indication = pin!(self.lower.receive(&mut *bundle_delivery_indication_buffer));
                let expiration = pin!(Self::wait_until(&mut self.delay_tolerant_payload_conditioning_entity.clock, awaited_expiration));

                match select3(delay_tolerant_payload_conditioning_entity_input, bundle_delivery_indication, expiration).await {
                    Selected3::First(Ok(delay_tolerant_payload_conditioning_entity_input)) => Event::DelayTolerantPayloadConditioningEntityInput(delay_tolerant_payload_conditioning_entity_input),
                    Selected3::First(Err(input_error)) => return AsyncDelayTolerantPayloadConditioningEntityError::InputError(input_error),
                    Selected3::Second(Ok(bundle_delivery_indication)) => Event::BundleDeliveryIndication(bundle_delivery_indication),
                    Selected3::Second(Err(lower_error)) => return AsyncDelayTolerantPayloadConditioningEntityError::LowerError(lower_error),
                    Selected3::Third(()) => Event::Expiration,
                }
            };

            let is_expiration = matches!(event, Event::Expiration);

            let result = match event {
                Event::DelayTolerantPayloadConditioningEntityInput(delay_tolerant_payload_conditioning_entity_input) => self.apply(delay_tolerant_payload_conditioning_entity_input, &mut deliver_provider_errors).await,
                Event::BundleDeliveryIndication(bundle_delivery_indication) => {
                    let delay_tolerant_payload_conditioning_entity_outputs = self.delay_tolerant_payload_conditioning_entity.bundle_delivery_indication(bundle_delivery_indication);

                    Self::deliver(delay_tolerant_payload_conditioning_entity_outputs, &mut self.lower, &mut self.user, &mut deliver_provider_errors).await
                },
                Event::Expiration => Self::deliver(self.delay_tolerant_payload_conditioning_entity.expire_timers(), &mut self.lower, &mut self.user, &mut deliver_provider_errors).await,
            };

            if let Err(async_delay_tolerant_payload_conditioning_entity_error) = result {
                return match async_delay_tolerant_payload_conditioning_entity_error {
                    AsyncDelayTolerantPayloadConditioningEntityError::DelayTolerantPayloadConditioningEntityError(delay_tolerant_payload_conditioning_entity_error) => AsyncDelayTolerantPayloadConditioningEntityError::DelayTolerantPayloadConditioningEntityError(delay_tolerant_payload_conditioning_entity_error),
                    AsyncDelayTolerantPayloadConditioningEntityError::LowerError(lower_error) => AsyncDelayTolerantPayloadConditioningEntityError::LowerError(lower_error),
                    AsyncDelayTolerantPayloadConditioningEntityError::UserError(user_error) => AsyncDelayTolerantPayloadConditioningEntityError::UserError(user_error),
                };
            }

            if !is_expiration {
                failed_expiration.reset();
            } else if deliver_provider_errors.count() > 0 {
                failed_expiration.record(next_expiration);
            }
        }
    }

    /// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
    async fn apply<ApplicationDataItem: AsRef<[u8]>, Handler: HandleProviderError<DelayTolerantPayloadConditioningEntityError, User>>(&mut self, delay_tolerant_payload_conditioning_entity_input: DelayTolerantPayloadConditioningEntityInput<'_, ApplicationDataItem>, provider_error_handler: &mut Handler) -> Result<(), AsyncDelayTolerantPayloadConditioningEntityError<Lower::Error, User::Error>> {
        match delay_tolerant_payload_conditioning_entity_input {
            DelayTolerantPayloadConditioningEntityInput::RegisterRequest(register_request) => self.register_request(register_request).await,
            DelayTolerantPayloadConditioningEntityInput::UnregisterRequest(unregister_request) => {
                self.delay_tolerant_payload_conditioning_entity.unregister_request(unregister_request);

                Ok(())
            },
            DelayTolerantPayloadConditioningEntityInput::SendRequest(send_request) => Self::deliver(self.delay_tolerant_payload_conditioning_entity.send_request(send_request), &mut self.lower, &mut self.user, provider_error_handler).await,
        }
    }

    /// CCSDS 734.2-B-1 - E3.6 Payload Time Limit Check
    async fn wait_until(clock: &mut EntityClock, next_expiration: Option<DelayTolerantNetworkingTime>) {
        match next_expiration {
            Some(next_expiration) => clock.wait_until(next_expiration).await,
            None => pending().await,
        }
    }

    /// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
    async fn deliver<Handler: HandleProviderError<DelayTolerantPayloadConditioningEntityError, User>>(mut delay_tolerant_payload_conditioning_entity_outputs: DelayTolerantPayloadConditioningEntityOutputs<'_, 's, '_, EntityClock, Elision>, lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), AsyncDelayTolerantPayloadConditioningEntityError<Lower::Error, User::Error>> {
        loop {
            let delay_tolerant_payload_conditioning_entity_output = match delay_tolerant_payload_conditioning_entity_outputs.poll() {
                Ok(Some(delay_tolerant_payload_conditioning_entity_output)) => delay_tolerant_payload_conditioning_entity_output,
                Ok(None) => return Ok(()),
                Err(delay_tolerant_payload_conditioning_entity_error) => match provider_error_handler.handle(delay_tolerant_payload_conditioning_entity_error, user).await {
                    Ok(Polling::Continue) => continue,
                    Ok(Polling::Stop) => return Ok(()),
                    Err(unhandled_error) => return Err(AsyncDelayTolerantPayloadConditioningEntityError::from(unhandled_error)),
                },
            };

            match delay_tolerant_payload_conditioning_entity_output {
                DelayTolerantPayloadConditioningEntityOutput::SendRequest(send_request) => {
                    if let Err(lower_error) = lower.deliver(send_request).await {
                        return Err(AsyncDelayTolerantPayloadConditioningEntityError::LowerError(lower_error));
                    }
                },
                DelayTolerantPayloadConditioningEntityOutput::ItemIndication(user_application_indication) => {
                    if let Err(user_error) = user.deliver(user_application_indication).await {
                        return Err(AsyncDelayTolerantPayloadConditioningEntityError::UserError(user_error));
                    }
                },
                DelayTolerantPayloadConditioningEntityOutput::FaultIndication(fault_indication) => {
                    if let Err(user_error) = user.deliver(fault_indication).await {
                        return Err(AsyncDelayTolerantPayloadConditioningEntityError::UserError(user_error));
                    }
                },
            }
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::test_support::block_on;

    use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
    use crate::function::delay_tolerant_payload_conditioning::test::OPTIMIZATION;
    use crate::function::delay_tolerant_payload_conditioning::test::TRANSPORT;
    use crate::function::delay_tolerant_payload_conditioning::test::TestElisionFunction;
    use crate::function::delay_tolerant_payload_conditioning::test::UNCONDITIONED;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier;
    use crate::function::delay_tolerant_payload_conditioning::test::transmission_profiles;
    use crate::protocol_data_unit::extended_class_of_service_block::ExtendedClassOfServiceBlockError;
    use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
    use crate::service::async_test::TestBundleProtocolService;
    use crate::service::async_test::TestInputs;
    use crate::service::async_test::TestIoError;
    use crate::service::async_test::TestUserApplication;
    use crate::service::bundle_protocol_service::BundleProtocolServiceError;
    use crate::service::delay_tolerant_payload_conditioning_entity::AsyncDelayTolerantPayloadConditioningEntityError;
    use crate::service::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityError;
    use crate::service::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityInput;
    use crate::service::delay_tolerant_payload_conditioning_entity::async_delay_tolerant_payload_conditioning_entity::AsyncDelayTolerantPayloadConditioningEntity;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntity;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::TestClock;
    use crate::service::delay_tolerant_payload_conditioning_service::FaultExpression;
    use crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest;
    use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;
    use crate::service::delay_tolerant_payload_conditioning_service::unregister_request::UnregisterRequest;

    macro_rules! async_entity {
        ($async_entity:ident, $scheme_specific_part:expr, $transmission_profiles:expr) => {
            delay_tolerant_payload_conditioning_state!(state);

            let delay_tolerant_payload_conditioning_entity = DelayTolerantPayloadConditioningEntity::new(
                endpoint_identifier($scheme_specific_part),
                $transmission_profiles,
                ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS,
                state,
                TestClock { seconds: 10 },
                TestElisionFunction { invocations: 0 },
            );
            let mut $async_entity = AsyncDelayTolerantPayloadConditioningEntity::new(delay_tolerant_payload_conditioning_entity, TestBundleProtocolService::new(b"1.1", 10), TestUserApplication::new());
        };
    }

    const PROTOCOL_DATA_UNIT: [u8; 7] = [0b0000_0000, UNCONDITIONED as u8, 0, 7, 1, 1, b'a'];

    #[test]
    fn send_request_delivers_the_bundle_protocol_send_request() {
        let transmission_profiles = transmission_profiles();

        async_entity!(async_entity, b"1.1", &transmission_profiles);

        assert_eq!(block_on(async_entity.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), UNCONDITIONED))), Ok(()));
        assert_eq!(async_entity.lower().sent.count, 1);
        assert_eq!(async_entity.lower().sent.destination(0), b"ipn:2.1");
        assert_eq!(async_entity.lower().sent.application_data_unit(0), &PROTOCOL_DATA_UNIT);
    }

    #[test]
    fn send_request_delivers_a_fault_indication() {
        let transmission_profiles = transmission_profiles();

        async_entity!(async_entity, b"1.1", &transmission_profiles);

        assert_eq!(block_on(async_entity.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), 9))), Ok(()));
        assert_eq!(async_entity.user().items.fault, Some(FaultExpression::ProcedureError(DelayTolerantPayloadConditioningProcedureError::UnknownTransmissionProfile)));
        assert_eq!(async_entity.lower().sent.count, 0);
    }

    #[test]
    fn register_request_delivers_a_fault_indication() {
        let transmission_profiles = transmission_profiles();

        async_entity!(async_entity, b"2.1", &transmission_profiles);

        assert_eq!(block_on(async_entity.register_request(RegisterRequest::new(1, 7, None))), Ok(()));
        assert_eq!(async_entity.user().items.fault, None);
        assert_eq!(block_on(async_entity.register_request(RegisterRequest::new(2, 7, None))), Ok(()));
        assert_eq!(async_entity.user().items.fault, Some(FaultExpression::ProcedureError(DelayTolerantPayloadConditioningProcedureError::TopicRegisteredToAnotherUserApplication)));
    }

    #[test]
    fn bundle_delivery_indication_delivers_the_item_to_the_user_application() {
        let transmission_profiles = transmission_profiles();

        async_entity!(async_entity, b"2.1", &transmission_profiles);

        let mut buffer = [0u8; 64];

        async_entity.lower_mut().received.push(&PROTOCOL_DATA_UNIT);

        assert_eq!(block_on(async_entity.register_request(RegisterRequest::new(5, 7, None))), Ok(()));
        assert_eq!(block_on(async_entity.bundle_delivery_indication(&mut buffer)), Ok(()));
        assert_eq!(async_entity.user().items.count, 1);
        assert_eq!(async_entity.user().items.user_applications[0], 5);
        assert_eq!(async_entity.user().items.item(0), b"a");
    }

    #[test]
    fn expire_timers_delivers_the_aggregated_payload() {
        let transmission_profiles = transmission_profiles();

        async_entity!(async_entity, b"1.1", &transmission_profiles);

        assert_eq!(block_on(async_entity.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), OPTIMIZATION))), Ok(()));
        assert_eq!(async_entity.lower().sent.count, 0);

        async_entity.delay_tolerant_payload_conditioning_entity_mut().clock.seconds = 20;

        assert_eq!(block_on(async_entity.expire_timers()), Ok(()));
        assert_eq!(async_entity.lower().sent.count, 1);
        assert_eq!(async_entity.lower().sent.application_data_unit(0), &[0b0000_0000, OPTIMIZATION as u8, 0, 7, 1, 1, b'a']);
    }

    #[test]
    fn input_applies_each_request() {
        let transmission_profiles = transmission_profiles();

        async_entity!(async_entity, b"2.1", &transmission_profiles);

        let mut buffer = [0u8; 64];

        assert_eq!(block_on(async_entity.input(DelayTolerantPayloadConditioningEntityInput::<&[u8]>::RegisterRequest(RegisterRequest::new(5, 7, None)))), Ok(()));
        assert_eq!(block_on(async_entity.input(DelayTolerantPayloadConditioningEntityInput::SendRequest(SendRequest::new(b"a", 7, endpoint_identifier(b"1.1"), UNCONDITIONED)))), Ok(()));
        assert_eq!(async_entity.lower().sent.count, 1);
        assert_eq!(block_on(async_entity.input(DelayTolerantPayloadConditioningEntityInput::<&[u8]>::UnregisterRequest(UnregisterRequest::new(7)))), Ok(()));

        async_entity.lower_mut().received.push(&PROTOCOL_DATA_UNIT);

        assert_eq!(block_on(async_entity.bundle_delivery_indication(&mut buffer)), Ok(()));
        assert_eq!(async_entity.user().items.count, 0);
    }

    #[test]
    fn returns_lower_and_user_errors() {
        let transmission_profiles = transmission_profiles();

        async_entity!(async_entity, b"2.1", &transmission_profiles);

        let mut buffer = [0u8; 64];

        async_entity.lower_mut().capacity = 0;

        assert_eq!(block_on(async_entity.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"1.1"), UNCONDITIONED))), Err(AsyncDelayTolerantPayloadConditioningEntityError::LowerError(TestIoError::Rejected)));

        async_entity.lower_mut().received.failing = true;

        assert_eq!(block_on(async_entity.bundle_delivery_indication(&mut buffer)), Err(AsyncDelayTolerantPayloadConditioningEntityError::LowerError(TestIoError::Rejected)));

        async_entity.lower_mut().received.failing = false;
        async_entity.lower_mut().received.push(&PROTOCOL_DATA_UNIT);
        async_entity.user_mut().failing = true;

        assert_eq!(block_on(async_entity.register_request(RegisterRequest::new(5, 7, None))), Ok(()));
        assert_eq!(block_on(async_entity.bundle_delivery_indication(&mut buffer)), Err(AsyncDelayTolerantPayloadConditioningEntityError::UserError(TestIoError::Rejected)));
        assert_eq!(block_on(async_entity.register_request(RegisterRequest::new(6, 7, None))), Err(AsyncDelayTolerantPayloadConditioningEntityError::UserError(TestIoError::Rejected)));
    }

    #[test]
    fn returns_the_delay_tolerant_payload_conditioning_entity_error() {
        let mut transmission_profiles = transmission_profiles();

        transmission_profiles[2].delivery_options.extended_class_of_service = Some(ExtendedClassOfServiceBlock {
            flags: 0x04,
            ordinal: 0,
            flow_label: None,
        });

        async_entity!(async_entity, b"1.1", &transmission_profiles);

        assert_eq!(
            block_on(async_entity.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), UNCONDITIONED))),
            Err(AsyncDelayTolerantPayloadConditioningEntityError::DelayTolerantPayloadConditioningEntityError(DelayTolerantPayloadConditioningEntityError::BundleProtocolServiceError(BundleProtocolServiceError::ExtendedClassOfServiceBlockError(ExtendedClassOfServiceBlockError::InconsistentFlowLabel))))
        );
        assert_eq!(async_entity.lower().sent.count, 0);
    }

    #[test]
    fn run_returns_the_input_error() {
        let transmission_profiles = transmission_profiles();

        async_entity!(async_entity, b"1.1", &transmission_profiles);

        let mut inputs = TestInputs::new(Some(DelayTolerantPayloadConditioningEntityInput::SendRequest(SendRequest::new(&b"a"[..], 7, endpoint_identifier(b"2.1"), UNCONDITIONED))), false);
        let mut input_buffer = [0u8; 64];
        let mut bundle_delivery_indication_buffer = [0u8; 64];

        assert_eq!(block_on(async_entity.run(&mut inputs, &mut input_buffer, &mut bundle_delivery_indication_buffer)), AsyncDelayTolerantPayloadConditioningEntityError::InputError(TestIoError::Exhausted));
        assert_eq!(async_entity.lower().sent.count, 1);
    }

    #[test]
    fn run_retransmits_at_the_next_expiration() {
        let transmission_profiles = transmission_profiles();

        async_entity!(async_entity, b"1.1", &transmission_profiles);

        let mut inputs = TestInputs::new(Some(DelayTolerantPayloadConditioningEntityInput::SendRequest(SendRequest::new(&b"a"[..], 7, endpoint_identifier(b"2.1"), TRANSPORT))), true);
        let mut input_buffer = [0u8; 64];
        let mut bundle_delivery_indication_buffer = [0u8; 64];

        async_entity.lower_mut().capacity = 2;

        assert_eq!(block_on(async_entity.run(&mut inputs, &mut input_buffer, &mut bundle_delivery_indication_buffer)), AsyncDelayTolerantPayloadConditioningEntityError::LowerError(TestIoError::Rejected));
        assert_eq!(async_entity.lower().sent.count, 2);
        assert_eq!(async_entity.delay_tolerant_payload_conditioning_entity().clock.seconds, 60);
    }

    #[test]
    fn run_delivers_received_items() {
        let transmission_profiles = transmission_profiles();

        async_entity!(async_entity, b"2.1", &transmission_profiles);

        let mut inputs = TestInputs::new(Some(DelayTolerantPayloadConditioningEntityInput::<&[u8]>::RegisterRequest(RegisterRequest::new(5, 7, None))), true);
        let mut input_buffer = [0u8; 64];
        let mut bundle_delivery_indication_buffer = [0u8; 64];

        async_entity.lower_mut().received.push(&PROTOCOL_DATA_UNIT);
        async_entity.lower_mut().received.pending_when_empty = false;

        assert_eq!(block_on(async_entity.run(&mut inputs, &mut input_buffer, &mut bundle_delivery_indication_buffer)), AsyncDelayTolerantPayloadConditioningEntityError::LowerError(TestIoError::Exhausted));
        assert_eq!(async_entity.user().items.item(0), b"a");
    }

    #[test]
    fn run_delivers_delay_tolerant_payload_conditioning_entity_errors_and_continues() {
        let mut transmission_profiles = transmission_profiles();

        transmission_profiles[2].delivery_options.extended_class_of_service = Some(ExtendedClassOfServiceBlock {
            flags: 0x04,
            ordinal: 0,
            flow_label: None,
        });

        async_entity!(async_entity, b"1.1", &transmission_profiles);

        let mut inputs = TestInputs::new(Some(DelayTolerantPayloadConditioningEntityInput::SendRequest(SendRequest::new(&b"a"[..], 7, endpoint_identifier(b"2.1"), UNCONDITIONED))), false);

        assert_eq!(block_on(async_entity.run(&mut inputs, &mut [0; 64], &mut [0; 64])), AsyncDelayTolerantPayloadConditioningEntityError::InputError(TestIoError::Exhausted));
        assert_eq!(async_entity.user().provider_errors, 1);
        assert_eq!(async_entity.lower().sent.count, 0);
    }

    #[test]
    fn exposes_the_delay_tolerant_payload_conditioning_entity_lower_and_user() {
        let transmission_profiles = transmission_profiles();

        async_entity!(async_entity, b"1.1", &transmission_profiles);

        async_entity.delay_tolerant_payload_conditioning_entity_mut().clock.seconds = 20;
        async_entity.lower_mut().capacity = 4;
        async_entity.user_mut().failing = true;

        assert_eq!(async_entity.delay_tolerant_payload_conditioning_entity().clock.seconds, 20);
        assert_eq!(async_entity.lower().capacity, 4);
        assert!(async_entity.user().failing);
    }
}
