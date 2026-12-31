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
use ccsds_io_rs::select::Selected3;
use ccsds_io_rs::select::select3;

pub use crate::service::engine::AsyncEngineError;
pub use crate::service::engine::EngineInput;
pub use crate::service::engine::engine::Engine;

use crate::function::RandomNumberGenerator;
use crate::function::licklider_transmission_protocol_authentication::AuthenticationCryptography;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::service_data_aggregation::ClientDataUnitLength;
use crate::service::engine::Clock;
use crate::service::engine::EngineError;
use crate::service::engine::EngineOutput;
use crate::service::engine::engine::EngineOutputs;
use crate::service::licklider_transmission_protocol_service::Indication;
use crate::service::licklider_transmission_protocol_service::cancel_reception_request::CancelReceptionRequest;
use crate::service::licklider_transmission_protocol_service::cancel_transmission_request::CancelTransmissionRequest;
use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
use crate::service::service_data_aggregation_service::service_data_aggregation_indication::ServiceDataAggregationIndication;
use crate::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;
use crate::service::underlying_communication_protocol_service::segment_request::SegmentRequest;

/// RFC 5326 - 6 Internal Procedures
enum Event<'b, Address> {
    EngineInput(EngineInput<&'b [u8]>),
    Segment(&'b [u8], Address),
    Expiration,
}

/// RFC 5326 - 6 Internal Procedures
pub struct AsyncEngine<'s, Mib: ManagementInformationBase, EngineClock, Random, Cryptography, DataUnitLength, Lower, User> {
    engine: Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength>,
    lower: Lower,
    user: User,
}

impl<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength, Lower, User> AsyncEngine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength, Lower, User>
where
    Mib: ManagementInformationBase,
    EngineClock: Clock + Alarm<Instant = Duration>,
    Random: RandomNumberGenerator,
    Cryptography: AuthenticationCryptography,
    DataUnitLength: ClientDataUnitLength,
    Lower: for<'a> Deliver<SegmentRequest<'a, Mib::Address>> + for<'b> Receive<Item<'b> = (&'b [u8], Mib::Address)>,
    User: for<'a> Deliver<Indication<'a>> + for<'a> Deliver<ServiceDataAggregationIndication<Indication<'a>>>,
{
    /// RFC 5326 - 6 Internal Procedures
    pub fn new(engine: Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength>, lower: Lower, user: User) -> Self {
        Self {
            engine,
            lower,
            user,
        }
    }

    pub fn engine(&self) -> &Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        &self.engine
    }

    pub fn engine_mut(&mut self) -> &mut Engine<'s, Mib, EngineClock, Random, Cryptography, DataUnitLength> {
        &mut self.engine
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

    /// RFC 5326 - 4.1 Transmission Request
    pub async fn transmission_request<ClientServiceData: AsRef<[u8]>>(&mut self, transmission_request: TransmissionRequest<ClientServiceData>) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        let engine_outputs = self.engine.transmission_request(transmission_request);

        Self::deliver(engine_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 734.1-B-1 - 7.2.3.4.1 Transmission Initiation
    pub async fn service_data_aggregation_transmission_request<ClientServiceData: AsRef<[u8]>>(&mut self, service_data_aggregation_transmission_request: ServiceDataAggregationTransmissionRequest<ClientServiceData>) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        let engine_outputs = self.engine.service_data_aggregation_transmission_request(service_data_aggregation_transmission_request);

        Self::deliver(engine_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5326 - 4.2 Cancellation Request
    pub async fn cancel_transmission_request(&mut self, cancel_transmission_request: CancelTransmissionRequest) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        let engine_outputs = self.engine.cancel_transmission_request(cancel_transmission_request);

        Self::deliver(engine_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5326 - 4.2 Cancellation Request
    pub async fn cancel_reception_request(&mut self, cancel_reception_request: CancelReceptionRequest) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        let engine_outputs = self.engine.cancel_reception_request(cancel_reception_request);

        Self::deliver(engine_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5326 - 6.1 Start Transmission
    pub async fn start_transmission(&mut self, remote_engine_identifier: u64) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        let engine_outputs = self.engine.start_transmission(remote_engine_identifier);

        Self::deliver(engine_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5326 - 6.4 Stop Transmission
    pub async fn stop_transmission(&mut self, remote_engine_identifier: u64) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        let engine_outputs = self.engine.stop_transmission(remote_engine_identifier);

        Self::deliver(engine_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5326 - 6.6 Resume Timers
    pub async fn start_reception(&mut self, remote_engine_identifier: u64) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        let engine_outputs = self.engine.start_reception(remote_engine_identifier);

        Self::deliver(engine_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5326 - 6.5 Suspend Timers
    pub async fn stop_reception(&mut self, remote_engine_identifier: u64) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        let engine_outputs = self.engine.stop_reception(remote_engine_identifier);

        Self::deliver(engine_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5326 - 6 Internal Procedures
    pub async fn expire_timers(&mut self) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        let engine_outputs = self.engine.expire_timers();

        Self::deliver(engine_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5326 - 6 Internal Procedures
    pub async fn receive(&mut self, buffer: &mut [u8]) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        let (segment, underlying_communication_protocols_address) = match self.lower.receive(buffer).await {
            Ok(received) => received,
            Err(lower_error) => return Err(AsyncEngineError::LowerError(lower_error)),
        };

        let engine_outputs = self.engine.receive(segment, underlying_communication_protocols_address);

        Self::deliver(engine_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// RFC 5326 - 6 Internal Procedures
    pub async fn input<ClientServiceData: AsRef<[u8]>>(&mut self, engine_input: EngineInput<ClientServiceData>) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        self.apply(engine_input, &mut ReturnProviderErrors).await
    }

    /// RFC 5326 - 6 Internal Procedures
    pub async fn run<Inputs>(&mut self, inputs: &mut Inputs, input_buffer: &mut [u8], segment_buffer: &mut [u8]) -> AsyncEngineError<Cryptography::Error, Lower::Error, User::Error, Inputs::Error>
    where
        Inputs: for<'b> Receive<Item<'b> = EngineInput<&'b [u8]>>,
        User: Deliver<EngineError<Cryptography::Error>>,
    {
        let mut failed_expiration = FailedExpiration::new();

        loop {
            let next_expiration = self.engine.next_expiration();
            let awaited_expiration = failed_expiration.awaited(next_expiration);
            let mut deliver_provider_errors = DeliverProviderErrors::new();

            let event = {
                let engine_input = pin!(inputs.receive(&mut *input_buffer));
                let received = pin!(self.lower.receive(&mut *segment_buffer));
                let expiration = pin!(Self::wait_until(&mut self.engine.clock, awaited_expiration));

                match select3(engine_input, received, expiration).await {
                    Selected3::First(Ok(engine_input)) => Event::EngineInput(engine_input),
                    Selected3::First(Err(input_error)) => return AsyncEngineError::InputError(input_error),
                    Selected3::Second(Ok((segment, underlying_communication_protocols_address))) => Event::Segment(segment, underlying_communication_protocols_address),
                    Selected3::Second(Err(lower_error)) => return AsyncEngineError::LowerError(lower_error),
                    Selected3::Third(()) => Event::Expiration,
                }
            };

            let is_expiration = matches!(event, Event::Expiration);

            let result = match event {
                Event::EngineInput(engine_input) => self.apply(engine_input, &mut deliver_provider_errors).await,
                Event::Segment(segment, underlying_communication_protocols_address) => {
                    let engine_outputs = self.engine.receive(segment, underlying_communication_protocols_address);

                    Self::deliver(engine_outputs, &mut self.lower, &mut self.user, &mut deliver_provider_errors).await
                },
                Event::Expiration => Self::deliver(self.engine.expire_timers(), &mut self.lower, &mut self.user, &mut deliver_provider_errors).await,
            };

            if let Err(async_engine_error) = result {
                return match async_engine_error {
                    AsyncEngineError::EngineError(engine_error) => AsyncEngineError::EngineError(engine_error),
                    AsyncEngineError::LowerError(lower_error) => AsyncEngineError::LowerError(lower_error),
                    AsyncEngineError::UserError(user_error) => AsyncEngineError::UserError(user_error),
                };
            }

            if !is_expiration {
                failed_expiration.reset();
            } else if deliver_provider_errors.count() > 0 {
                failed_expiration.record(next_expiration);
            }
        }
    }

    /// RFC 5326 - 6 Internal Procedures
    async fn apply<ClientServiceData: AsRef<[u8]>, Handler: HandleProviderError<EngineError<Cryptography::Error>, User>>(&mut self, engine_input: EngineInput<ClientServiceData>, provider_error_handler: &mut Handler) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        match engine_input {
            EngineInput::TransmissionRequest(transmission_request) => Self::deliver(self.engine.transmission_request(transmission_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            EngineInput::ServiceDataAggregationTransmissionRequest(service_data_aggregation_transmission_request) => Self::deliver(self.engine.service_data_aggregation_transmission_request(service_data_aggregation_transmission_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            EngineInput::CancelTransmissionRequest(cancel_transmission_request) => Self::deliver(self.engine.cancel_transmission_request(cancel_transmission_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            EngineInput::CancelReceptionRequest(cancel_reception_request) => Self::deliver(self.engine.cancel_reception_request(cancel_reception_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            EngineInput::StartTransmission(remote_engine_identifier) => Self::deliver(self.engine.start_transmission(remote_engine_identifier), &mut self.lower, &mut self.user, provider_error_handler).await,
            EngineInput::StopTransmission(remote_engine_identifier) => Self::deliver(self.engine.stop_transmission(remote_engine_identifier), &mut self.lower, &mut self.user, provider_error_handler).await,
            EngineInput::StartReception(remote_engine_identifier) => Self::deliver(self.engine.start_reception(remote_engine_identifier), &mut self.lower, &mut self.user, provider_error_handler).await,
            EngineInput::StopReception(remote_engine_identifier) => Self::deliver(self.engine.stop_reception(remote_engine_identifier), &mut self.lower, &mut self.user, provider_error_handler).await,
        }
    }

    /// RFC 5326 - 6 Internal Procedures
    async fn wait_until(clock: &mut EngineClock, next_expiration: Option<Duration>) {
        match next_expiration {
            Some(next_expiration) => clock.wait_until(next_expiration).await,
            None => pending().await,
        }
    }

    /// RFC 5326 - 6 Internal Procedures
    async fn deliver<Handler: HandleProviderError<EngineError<Cryptography::Error>, User>>(mut engine_outputs: EngineOutputs<'_, 's, '_, Mib, EngineClock, Random, Cryptography, DataUnitLength>, lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), AsyncEngineError<Cryptography::Error, Lower::Error, User::Error>> {
        loop {
            let engine_output = match engine_outputs.poll() {
                Ok(Some(engine_output)) => engine_output,
                Ok(None) => return Ok(()),
                Err(engine_error) => match provider_error_handler.handle(engine_error, user).await {
                    Ok(Polling::Continue) => continue,
                    Ok(Polling::Stop) => return Ok(()),
                    Err(unhandled_error) => return Err(AsyncEngineError::from(unhandled_error)),
                },
            };

            match engine_output {
                EngineOutput::SegmentRequest(segment_request) => {
                    if let Err(lower_error) = lower.deliver(segment_request).await {
                        return Err(AsyncEngineError::LowerError(lower_error));
                    }
                },
                EngineOutput::Indication(indication) => {
                    if let Err(user_error) = user.deliver(indication).await {
                        return Err(AsyncEngineError::UserError(user_error));
                    }
                },
                EngineOutput::ServiceDataAggregationIndication(service_data_aggregation_indication) => {
                    if let Err(user_error) = user.deliver(service_data_aggregation_indication).await {
                        return Err(AsyncEngineError::UserError(user_error));
                    }
                },
            }
        }
    }
}

#[cfg(test)]
mod test {
    use core::convert::Infallible;
    use core::future::pending;
    use core::future::ready;
    use core::pin::pin;
    use core::time::Duration;

    use ccsds_io_rs::alarm::Alarm;
    use ccsds_io_rs::deliver::Deliver;
    use ccsds_io_rs::error_type::ErrorType;
    use ccsds_io_rs::provider_error::PROVIDER_ERRORS_MAXIMUM;
    use ccsds_io_rs::receive::Receive;
    use ccsds_io_rs::select::Selected2;
    use ccsds_io_rs::select::select2;
    use ccsds_io_rs::test_support::block_on;

    use crate::function::ProcedureError;
    use crate::function::test::CLIENT_SERVICE_IDENTIFIER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::TestClientDataUnitLength;
    use crate::function::test::TestCryptography;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRandomNumberGenerator;
    use crate::service::engine::AsyncEngineError;
    use crate::service::engine::EngineError;
    use crate::service::engine::EngineInput;
    use crate::service::engine::async_engine::AsyncEngine;
    use crate::service::licklider_transmission_protocol_service::Indication;
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
    use crate::service::service_data_aggregation_service::service_data_aggregation_indication::ServiceDataAggregationIndication;
    use crate::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;
    use crate::service::test::Loopback;
    use crate::service::test::Recorder;
    use crate::service::test::TestClock;
    use crate::service::test::TestIndication;
    use crate::service::test::block;
    use crate::service::test::test_engines;
    use crate::service::underlying_communication_protocol_service::segment_request::SegmentRequest;

    impl Alarm for TestClock {
        type Instant = Duration;

        async fn wait_until(&mut self, instant: Self::Instant) {
            self.now = self.now.max(instant);
        }
    }

    impl ErrorType for Recorder {
        type Error = Infallible;
    }

    impl<'a> Deliver<Indication<'a>> for Recorder {
        async fn deliver(&mut self, indication: Indication<'a>) -> Result<(), Self::Error> {
            self.record(None, indication);

            Ok(())
        }
    }

    impl<'a> Deliver<ServiceDataAggregationIndication<Indication<'a>>> for Recorder {
        async fn deliver(&mut self, service_data_aggregation_indication: ServiceDataAggregationIndication<Indication<'a>>) -> Result<(), Self::Error> {
            self.record(Some(service_data_aggregation_indication.service_access_point.client_service_identifier), service_data_aggregation_indication.indication);

            Ok(())
        }
    }

    impl<CryptographyError> Deliver<EngineError<CryptographyError>> for Recorder {
        async fn deliver(&mut self, _engine_error: EngineError<CryptographyError>) -> Result<(), Self::Error> {
            self.provider_errors += 1;

            Ok(())
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum TestLowerError {
        Full,
        BufferTooShort,
    }

    struct TestLower {
        outgoing: Loopback,
        incoming: Loopback,
        incoming_index: usize,
        source_address: u16,
        capacity: usize,
    }

    impl TestLower {
        fn new(source_address: u64, capacity: usize) -> Self {
            Self {
                outgoing: Loopback::new(),
                incoming: Loopback::new(),
                incoming_index: 0,
                source_address: source_address as u16,
                capacity,
            }
        }
    }

    impl ErrorType for TestLower {
        type Error = TestLowerError;
    }

    impl<'a> Deliver<SegmentRequest<'a, u16>> for TestLower {
        async fn deliver(&mut self, segment_request: SegmentRequest<'a, u16>) -> Result<(), Self::Error> {
            if self.outgoing.count >= self.capacity {
                return Err(TestLowerError::Full);
            }

            self.outgoing.store(segment_request.segment);

            Ok(())
        }
    }

    impl Receive for TestLower {
        type Item<'b> = (&'b [u8], u16);

        async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
            if self.incoming_index >= self.incoming.count {
                return pending().await;
            }

            let segment_length = self.incoming.lengths[self.incoming_index];

            let segment = match buffer.get_mut(..segment_length) {
                Some(segment) => segment,
                None => return Err(TestLowerError::BufferTooShort),
            };

            segment.copy_from_slice(&self.incoming.segments[self.incoming_index][..segment_length]);

            self.incoming_index += 1;

            Ok((segment, self.source_address))
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum TestInputsError {
        Exhausted,
        BufferTooShort,
    }

    struct TestInputs<'d> {
        engine_inputs: &'d [EngineInput<&'d [u8]>],
        index: usize,
        pending_when_exhausted: bool,
    }

    impl ErrorType for TestInputs<'_> {
        type Error = TestInputsError;
    }

    impl Receive for TestInputs<'_> {
        type Item<'b> = EngineInput<&'b [u8]>;

        async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
            let engine_input = match self.engine_inputs.get(self.index) {
                Some(engine_input) => *engine_input,
                None if self.pending_when_exhausted => return pending().await,
                None => return Err(TestInputsError::Exhausted),
            };

            self.index += 1;

            let transmission_request = match engine_input {
                EngineInput::TransmissionRequest(transmission_request) => transmission_request,
                EngineInput::ServiceDataAggregationTransmissionRequest(service_data_aggregation_transmission_request) => service_data_aggregation_transmission_request.transmission_request,
                EngineInput::CancelTransmissionRequest(cancel_transmission_request) => return Ok(EngineInput::CancelTransmissionRequest(cancel_transmission_request)),
                EngineInput::CancelReceptionRequest(cancel_reception_request) => return Ok(EngineInput::CancelReceptionRequest(cancel_reception_request)),
                EngineInput::StartTransmission(remote_engine_identifier) => return Ok(EngineInput::StartTransmission(remote_engine_identifier)),
                EngineInput::StopTransmission(remote_engine_identifier) => return Ok(EngineInput::StopTransmission(remote_engine_identifier)),
                EngineInput::StartReception(remote_engine_identifier) => return Ok(EngineInput::StartReception(remote_engine_identifier)),
                EngineInput::StopReception(remote_engine_identifier) => return Ok(EngineInput::StopReception(remote_engine_identifier)),
            };

            let client_service_data_to_send = match buffer.get_mut(..transmission_request.client_service_data_to_send.len()) {
                Some(client_service_data_to_send) => client_service_data_to_send,
                None => return Err(TestInputsError::BufferTooShort),
            };

            client_service_data_to_send.copy_from_slice(transmission_request.client_service_data_to_send);

            let copied_transmission_request = TransmissionRequest {
                destination_client_service_identifier: transmission_request.destination_client_service_identifier,
                destination_ltp_engine_identifier: transmission_request.destination_ltp_engine_identifier,
                client_service_data_to_send: &*client_service_data_to_send,
                length_of_the_red_part_of_the_data: transmission_request.length_of_the_red_part_of_the_data,
            };

            match engine_input {
                EngineInput::ServiceDataAggregationTransmissionRequest(_) => Ok(EngineInput::ServiceDataAggregationTransmissionRequest(ServiceDataAggregationTransmissionRequest { transmission_request: copied_transmission_request })),
                _ => Ok(EngineInput::TransmissionRequest(copied_transmission_request)),
            }
        }
    }

    type TestAsyncEngine<'s> = AsyncEngine<'s, TestManagementInformationBase, TestClock, TestRandomNumberGenerator, TestCryptography, TestClientDataUnitLength, TestLower, Recorder>;

    fn transmission_request(block: &[u8]) -> TransmissionRequest<&[u8]> {
        match TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, block, block.len()) {
            Ok(transmission_request) => transmission_request,
            Err(error) => panic!("invalid transmission request: {:?}", error),
        }
    }

    fn forward(from: &mut TestAsyncEngine<'_>, to: &mut TestAsyncEngine<'_>) -> usize {
        let count = from.lower().outgoing.count;

        for index in 0..count {
            let segment_length = from.lower().outgoing.lengths[index];

            to.lower_mut().incoming.store(&from.lower().outgoing.segments[index][..segment_length]);
        }

        from.lower_mut().outgoing.count = 0;

        let mut buffer = [0u8; 1024];

        for _ in 0..count {
            assert_eq!(block_on(to.receive(&mut buffer)), Ok(()));
        }

        to.lower_mut().incoming.count = 0;
        to.lower_mut().incoming_index = 0;

        count
    }

    #[test]
    fn transfers_a_red_block_end_to_end() {
        test_engines!(sender, receiver);

        let block = block();
        let mut async_sender = AsyncEngine::new(sender.engine, TestLower::new(LOCAL_ENGINE_IDENTIFIER, 32), Recorder::new());
        let mut async_receiver = AsyncEngine::new(receiver.engine, TestLower::new(REMOTE_ENGINE_IDENTIFIER, 32), Recorder::new());

        assert_eq!(block_on(async_sender.transmission_request(transmission_request(&block))), Ok(()));

        while forward(&mut async_sender, &mut async_receiver) + forward(&mut async_receiver, &mut async_sender) > 0 {}

        assert!(async_sender.user().indications().eq([TestIndication::TransmissionSessionStart, TestIndication::InitialTransmissionCompletion, TestIndication::TransmissionSessionCompletion]));
        assert!(async_receiver.user().indications().eq([TestIndication::ReceptionSessionStart, TestIndication::RedPartReception { length: 40, end_of_block: true }]));
        assert_eq!(async_receiver.user().block[..40], block);
        assert_eq!(async_sender.engine().next_expiration(), None);
        assert_eq!(async_receiver.engine().next_expiration(), None);
    }

    #[test]
    fn returns_lower_error() {
        test_engines!(sender, receiver);

        let block = block();
        let mut async_sender = AsyncEngine::new(sender.engine, TestLower::new(LOCAL_ENGINE_IDENTIFIER, 0), Recorder::new());

        assert_eq!(block_on(async_sender.transmission_request(transmission_request(&block))), Err(AsyncEngineError::LowerError(TestLowerError::Full)));
        assert_eq!(receiver.loopback.count, 0);
    }

    #[test]
    fn applies_each_engine_input() {
        test_engines!(sender, receiver);

        let block = block();
        let mut async_sender = AsyncEngine::new(sender.engine, TestLower::new(LOCAL_ENGINE_IDENTIFIER, 32), Recorder::new());

        assert_eq!(block_on(async_sender.input(EngineInput::<&[u8]>::StopTransmission(REMOTE_ENGINE_IDENTIFIER))), Ok(()));
        assert_eq!(block_on(async_sender.input(EngineInput::TransmissionRequest(transmission_request(&block)))), Ok(()));
        assert_eq!(async_sender.lower().outgoing.count, 0);
        assert_eq!(block_on(async_sender.input(EngineInput::<&[u8]>::StartTransmission(REMOTE_ENGINE_IDENTIFIER))), Ok(()));
        assert_eq!(async_sender.lower().outgoing.count, 1);
        assert_eq!(block_on(async_sender.input(EngineInput::<&[u8]>::StopReception(REMOTE_ENGINE_IDENTIFIER))), Ok(()));
        assert_eq!(async_sender.engine().next_expiration(), None);
        assert_eq!(block_on(async_sender.input(EngineInput::<&[u8]>::StartReception(REMOTE_ENGINE_IDENTIFIER))), Ok(()));
        assert!(async_sender.engine().next_expiration().is_some());
        assert_eq!(receiver.loopback.count, 0);
    }

    #[test]
    fn run_returns_input_error() {
        test_engines!(sender, receiver);

        let block = block();
        let engine_inputs = [EngineInput::StopTransmission(REMOTE_ENGINE_IDENTIFIER), EngineInput::TransmissionRequest(transmission_request(&block))];
        let mut inputs = TestInputs { engine_inputs: &engine_inputs, index: 0, pending_when_exhausted: false };
        let mut async_sender = AsyncEngine::new(sender.engine, TestLower::new(LOCAL_ENGINE_IDENTIFIER, 32), Recorder::new());
        let mut input_buffer = [0u8; 64];
        let mut segment_buffer = [0u8; 1024];

        assert_eq!(block_on(async_sender.run(&mut inputs, &mut input_buffer, &mut segment_buffer)), AsyncEngineError::InputError(TestInputsError::Exhausted));
        assert_eq!(inputs.index, 2);
        assert_eq!(async_sender.lower().outgoing.count, 0);
        assert!(async_sender.user().indications().eq([TestIndication::TransmissionSessionStart]));
        assert_eq!(receiver.loopback.count, 0);
    }

    #[test]
    fn run_retransmits_a_checkpoint_at_the_next_expiration() {
        test_engines!(sender, receiver);

        let block = block();
        let engine_inputs = [EngineInput::TransmissionRequest(transmission_request(&block))];
        let mut inputs = TestInputs { engine_inputs: &engine_inputs, index: 0, pending_when_exhausted: true };
        let mut async_sender = AsyncEngine::new(sender.engine, TestLower::new(LOCAL_ENGINE_IDENTIFIER, 2), Recorder::new());
        let mut input_buffer = [0u8; 64];
        let mut segment_buffer = [0u8; 1024];

        assert_eq!(block_on(async_sender.run(&mut inputs, &mut input_buffer, &mut segment_buffer)), AsyncEngineError::LowerError(TestLowerError::Full));
        assert_eq!(async_sender.lower().outgoing.count, 2);
        assert!(async_sender.engine().clock.now > Duration::ZERO);
        assert_eq!(receiver.loopback.count, 0);
    }

    #[test]
    fn run_delivers_received_segments() {
        test_engines!(sender, receiver);

        let block = block();
        let mut async_sender = AsyncEngine::new(sender.engine, TestLower::new(LOCAL_ENGINE_IDENTIFIER, 32), Recorder::new());
        let mut async_receiver = AsyncEngine::new(receiver.engine, TestLower::new(REMOTE_ENGINE_IDENTIFIER, 1), Recorder::new());
        let mut inputs = TestInputs { engine_inputs: &[], index: 0, pending_when_exhausted: true };
        let mut input_buffer = [0u8; 64];
        let mut segment_buffer = [0u8; 1024];

        assert_eq!(block_on(async_sender.transmission_request(transmission_request(&block))), Ok(()));

        let segment_length = async_sender.lower().outgoing.lengths[0];

        async_receiver.lower_mut().incoming.store(&async_sender.lower().outgoing.segments[0][..segment_length]);

        assert_eq!(block_on(async_receiver.run(&mut inputs, &mut input_buffer, &mut segment_buffer)), AsyncEngineError::LowerError(TestLowerError::Full));
        assert!(async_receiver.user().indications().eq([TestIndication::ReceptionSessionStart, TestIndication::RedPartReception { length: 40, end_of_block: true }]));
        assert_eq!(async_receiver.lower().outgoing.count, 1);
        assert_eq!(async_receiver.user().block[..40], block);
    }

    #[test]
    fn run_delivers_engine_errors_and_continues() {
        test_engines!(sender, receiver);

        let block = block();
        let engine_inputs = [EngineInput::TransmissionRequest(transmission_request(&block)); 4];
        let mut inputs = TestInputs { engine_inputs: &engine_inputs, index: 0, pending_when_exhausted: false };
        let mut async_sender = AsyncEngine::new(sender.engine, TestLower::new(LOCAL_ENGINE_IDENTIFIER, 32), Recorder::new());

        assert_eq!(block_on(async_sender.run(&mut inputs, &mut [0; 64], &mut [0; 1024])), AsyncEngineError::InputError(TestInputsError::Exhausted));
        assert_eq!(async_sender.user().provider_errors, 2);
        assert_eq!(block_on(async_sender.transmission_request(transmission_request(&block))), Err(AsyncEngineError::EngineError(EngineError::ProcedureError(ProcedureError::TransmissionSessionPoolFull))));
        assert_eq!(async_sender.user().provider_errors, 2);
        assert_eq!(receiver.loopback.count, 0);
    }

    #[test]
    fn run_continues_when_the_reception_session_pool_is_full() {
        test_engines!(sender, receiver);

        let block = block();
        let mut async_sender = AsyncEngine::new(sender.engine, TestLower::new(LOCAL_ENGINE_IDENTIFIER, 32), Recorder::new());
        let mut async_receiver = AsyncEngine::new(receiver.engine, TestLower::new(REMOTE_ENGINE_IDENTIFIER, 32), Recorder::new());
        let mut inputs = TestInputs { engine_inputs: &[], index: 0, pending_when_exhausted: true };
        let mut input_buffer = [0u8; 64];
        let mut segment_buffer = [0u8; 1024];

        assert_eq!(block_on(async_sender.transmission_request(transmission_request(&block))), Ok(()));

        let segment_length = async_sender.lower().outgoing.lengths[0];

        async_receiver.lower_mut().incoming.store(&async_sender.lower().outgoing.segments[0][..segment_length]);
        async_receiver.engine_mut().engine_state.reception_sessions = &mut [];

        {
            let run = pin!(async_receiver.run(&mut inputs, &mut input_buffer, &mut segment_buffer));

            assert!(matches!(block_on(select2(run, pin!(ready(())))), Selected2::Second(())));
        }

        assert_eq!(async_receiver.user().provider_errors, 1);
    }

    #[test]
    fn run_waits_for_another_event_when_an_expiration_keeps_failing() {
        test_engines!(sender, receiver);

        let block = block();
        let mut async_sender = AsyncEngine::new(sender.engine, TestLower::new(LOCAL_ENGINE_IDENTIFIER, 32), Recorder::new());
        let mut inputs = TestInputs { engine_inputs: &[], index: 0, pending_when_exhausted: true };
        let mut input_buffer = [0u8; 64];
        let mut segment_buffer = [0u8; 1024];

        assert_eq!(block_on(async_sender.transmission_request(transmission_request(&block))), Ok(()));

        async_sender.engine_mut().engine_state.queue = &mut [];

        {
            let run = pin!(async_sender.run(&mut inputs, &mut input_buffer, &mut segment_buffer));

            assert!(matches!(block_on(select2(run, pin!(ready(())))), Selected2::Second(())));
        }

        assert_eq!(async_sender.user().provider_errors, PROVIDER_ERRORS_MAXIMUM);
        assert_eq!(receiver.loopback.count, 0);
    }

    #[test]
    fn exposes_engine_lower_and_user() {
        test_engines!(sender, receiver);

        let mut async_sender = AsyncEngine::new(sender.engine, TestLower::new(LOCAL_ENGINE_IDENTIFIER, 32), Recorder::new());

        async_sender.engine_mut().clock.now = Duration::from_secs(1);
        async_sender.lower_mut().capacity = 4;
        async_sender.user_mut().count = 0;

        assert_eq!(async_sender.engine().clock.now, Duration::from_secs(1));
        assert_eq!(async_sender.lower().capacity, 4);
        assert_eq!(async_sender.user().count, 0);
        assert_eq!(receiver.loopback.count, 0);
    }
}
