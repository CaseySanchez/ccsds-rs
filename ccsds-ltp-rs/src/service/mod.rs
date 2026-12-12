pub mod engine;
pub mod licklider_transmission_protocol_service;
pub mod service_data_aggregation_service;
pub mod underlying_communication_protocol_service;

#[cfg(test)]
pub(crate) mod test {
    use core::convert::Infallible;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;
    use core::time::Duration;

    use ccsds_io_rs::sender::Sender;

    use crate::function::test::CLIENT_SERVICE_IDENTIFIER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::service_data_aggregation::AggregationBuffer;
    use crate::function::service_data_aggregation::CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION;
    use crate::function::service_data_aggregation::ServiceDataAggregationError;
    use crate::function::test::TestClientDataUnitLength;
    use crate::function::test::TestCryptography;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRandomNumberGenerator;
    use crate::function::test::test_engine_state;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::service::engine::Clock;
    use crate::service::engine::EngineError;
    use crate::service::engine::engine::Engine;
    use crate::service::licklider_transmission_protocol_service::cancel_transmission_request::CancelTransmissionRequest;
    use crate::service::licklider_transmission_protocol_service::green_part_segment_arrival_indication::GreenPartSegmentArrivalIndication;
    use crate::service::licklider_transmission_protocol_service::initial_transmission_completion_indication::InitialTransmissionCompletionIndication;
    use crate::service::licklider_transmission_protocol_service::reception_session_cancellation_indication::ReceptionSessionCancellationIndication;
    use crate::service::licklider_transmission_protocol_service::reception_session_start_indication::ReceptionSessionStartIndication;
    use crate::service::licklider_transmission_protocol_service::red_part_reception_indication::RedPartReceptionIndication;
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
    use crate::service::licklider_transmission_protocol_service::transmission_session_cancellation_indication::TransmissionSessionCancellationIndication;
    use crate::service::licklider_transmission_protocol_service::transmission_session_completion_indication::TransmissionSessionCompletionIndication;
    use crate::service::licklider_transmission_protocol_service::transmission_session_start_indication::TransmissionSessionStartIndication;
    use crate::service::service_data_aggregation_service::service_data_aggregation_indication::ServiceDataAggregationIndication;
    use crate::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;
    use crate::service::underlying_communication_protocol_service::SegmentIndication;
    use crate::service::underlying_communication_protocol_service::SegmentRequest;

    const SEGMENT_CAPACITY: usize = 32;

    pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    #[derive(Debug, Clone, Copy, Default)]
    pub(crate) struct TestClock {
        pub(crate) now: Duration,
    }

    impl Clock for TestClock {
        fn now(&self) -> Duration {
            self.now
        }
    }

    #[derive(Debug)]
    pub(crate) struct TestLowerLayer {
        pub(crate) segments: [[u8; 1024]; SEGMENT_CAPACITY],
        pub(crate) lengths: [usize; SEGMENT_CAPACITY],
        pub(crate) count: usize,
    }

    impl TestLowerLayer {
        pub(crate) fn new() -> Self {
            Self {
                segments: [[0; 1024]; SEGMENT_CAPACITY],
                lengths: [0; SEGMENT_CAPACITY],
                count: 0,
            }
        }
    }

    impl<'p> Sender<SegmentRequest<'p, u16>> for TestLowerLayer {
        type Error = Infallible;

        async fn send(&mut self, segment_request: &SegmentRequest<'p, u16>) -> Result<(), Self::Error> {
            let length = segment_request.segment.len();

            self.segments[self.count][..length].copy_from_slice(segment_request.segment);
            self.lengths[self.count] = length;
            self.count += 1;

            Ok(())
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum TestIndication {
        TransmissionSessionStart,
        ReceptionSessionStart,
        GreenPartSegmentArrival { offset: u64, length: usize, end_of_block: bool },
        RedPartReception { length: usize, end_of_block: bool },
        InitialTransmissionCompletion,
        TransmissionSessionCompletion,
        TransmissionSessionCancellation { reason_code: ReasonCode },
        ReceptionSessionCancellation { reason_code: ReasonCode },
        ServiceDataAggregationRedPartReception { client_service_identifier: u64, length: usize },
        ServiceDataAggregationInitialTransmissionCompletion { client_service_identifier: u64 },
        ServiceDataAggregationTransmissionSessionCompletion { client_service_identifier: u64 },
        ServiceDataAggregationTransmissionSessionCancellation { client_service_identifier: u64, reason_code: ReasonCode },
        ServiceDataAggregationReceptionSessionCancellation { client_service_identifier: u64, reason_code: ReasonCode },
    }

    #[derive(Debug)]
    pub(crate) struct TestUser {
        pub(crate) indications: [Option<TestIndication>; SEGMENT_CAPACITY],
        pub(crate) count: usize,
        pub(crate) block: [u8; 64],
    }

    impl TestUser {
        pub(crate) fn new() -> Self {
            Self {
                indications: [None; SEGMENT_CAPACITY],
                count: 0,
                block: [0; 64],
            }
        }

        fn record(&mut self, test_indication: TestIndication) -> Result<(), Infallible> {
            self.indications[self.count] = Some(test_indication);
            self.count += 1;

            Ok(())
        }

        pub(crate) fn indications(&self) -> impl Iterator<Item = TestIndication> + '_ {
            self.indications[..self.count].iter().flatten().copied()
        }
    }

    impl Sender<TransmissionSessionStartIndication> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, _: &TransmissionSessionStartIndication) -> Result<(), Self::Error> {
            self.record(TestIndication::TransmissionSessionStart)
        }
    }

    impl Sender<ReceptionSessionStartIndication> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, _: &ReceptionSessionStartIndication) -> Result<(), Self::Error> {
            self.record(TestIndication::ReceptionSessionStart)
        }
    }

    impl<'p> Sender<GreenPartSegmentArrivalIndication<'p>> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &GreenPartSegmentArrivalIndication<'p>) -> Result<(), Self::Error> {
            let green_part_start = indication.offset as usize;
            let green_part_end = green_part_start + indication.green_part_bytes.len();

            self.block[green_part_start..green_part_end].copy_from_slice(indication.green_part_bytes);
            self.record(TestIndication::GreenPartSegmentArrival {
                offset: indication.offset,
                length: indication.green_part_bytes.len(),
                end_of_block: indication.end_of_block,
            })
        }
    }

    impl<'p> Sender<RedPartReceptionIndication<'p>> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &RedPartReceptionIndication<'p>) -> Result<(), Self::Error> {
            self.block[..indication.red_part_bytes.len()].copy_from_slice(indication.red_part_bytes);
            self.record(TestIndication::RedPartReception {
                length: indication.red_part_bytes.len(),
                end_of_block: indication.end_of_block,
            })
        }
    }

    impl Sender<InitialTransmissionCompletionIndication> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, _: &InitialTransmissionCompletionIndication) -> Result<(), Self::Error> {
            self.record(TestIndication::InitialTransmissionCompletion)
        }
    }

    impl Sender<TransmissionSessionCompletionIndication> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, _: &TransmissionSessionCompletionIndication) -> Result<(), Self::Error> {
            self.record(TestIndication::TransmissionSessionCompletion)
        }
    }

    impl Sender<TransmissionSessionCancellationIndication> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &TransmissionSessionCancellationIndication) -> Result<(), Self::Error> {
            self.record(TestIndication::TransmissionSessionCancellation { reason_code: indication.reason_code })
        }
    }

    impl Sender<ReceptionSessionCancellationIndication> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &ReceptionSessionCancellationIndication) -> Result<(), Self::Error> {
            self.record(TestIndication::ReceptionSessionCancellation { reason_code: indication.reason_code })
        }
    }

    impl<'p> Sender<ServiceDataAggregationIndication<RedPartReceptionIndication<'p>>> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &ServiceDataAggregationIndication<RedPartReceptionIndication<'p>>) -> Result<(), Self::Error> {
            self.record(TestIndication::ServiceDataAggregationRedPartReception {
                client_service_identifier: indication.service_access_point.client_service_identifier,
                length: indication.indication.red_part_bytes.len(),
            })
        }
    }

    impl Sender<ServiceDataAggregationIndication<InitialTransmissionCompletionIndication>> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &ServiceDataAggregationIndication<InitialTransmissionCompletionIndication>) -> Result<(), Self::Error> {
            self.record(TestIndication::ServiceDataAggregationInitialTransmissionCompletion {
                client_service_identifier: indication.service_access_point.client_service_identifier,
            })
        }
    }

    impl Sender<ServiceDataAggregationIndication<TransmissionSessionCompletionIndication>> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &ServiceDataAggregationIndication<TransmissionSessionCompletionIndication>) -> Result<(), Self::Error> {
            self.record(TestIndication::ServiceDataAggregationTransmissionSessionCompletion {
                client_service_identifier: indication.service_access_point.client_service_identifier,
            })
        }
    }

    impl Sender<ServiceDataAggregationIndication<TransmissionSessionCancellationIndication>> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &ServiceDataAggregationIndication<TransmissionSessionCancellationIndication>) -> Result<(), Self::Error> {
            self.record(TestIndication::ServiceDataAggregationTransmissionSessionCancellation {
                client_service_identifier: indication.service_access_point.client_service_identifier,
                reason_code: indication.indication.reason_code,
            })
        }
    }

    impl Sender<ServiceDataAggregationIndication<ReceptionSessionCancellationIndication>> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, indication: &ServiceDataAggregationIndication<ReceptionSessionCancellationIndication>) -> Result<(), Self::Error> {
            self.record(TestIndication::ServiceDataAggregationReceptionSessionCancellation {
                client_service_identifier: indication.service_access_point.client_service_identifier,
                reason_code: indication.indication.reason_code,
            })
        }
    }

    type TestEngine<'s> = Engine<'s, TestManagementInformationBase, TestClock, TestRandomNumberGenerator, TestCryptography, TestClientDataUnitLength, TestLowerLayer, TestUser>;

    const CLIENT_SERVICE_IDENTIFIERS: [u64; 2] = [CLIENT_SERVICE_IDENTIFIER, CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION];

    fn forward(from: &mut TestEngine<'_>, to: &mut TestEngine<'_>, mut lost: impl FnMut(usize) -> bool) -> usize {
        let source_address = from.management_information_base.local_engine_identifier as u16;
        let count = from.lower_layer.count;

        for index in 0..count {
            let segment = from.lower_layer.segments[index];
            let length = from.lower_layer.lengths[index];

            if !lost(index) {
                assert_eq!(block_on(to.segment_indication(&SegmentIndication::new(&segment[..length], source_address))), Ok(()));
            }
        }

        from.lower_layer.count = 0;

        count
    }

    fn exchange(sender: &mut TestEngine<'_>, receiver: &mut TestEngine<'_>) {
        while forward(sender, receiver, |_| false) + forward(receiver, sender, |_| false) > 0 {}
    }

    fn block() -> [u8; 40] {
        let mut block = [0u8; 40];

        for (index, octet) in block.iter_mut().enumerate() {
            *octet = index as u8;
        }

        block
    }

    macro_rules! test_engines {
        ($sender:ident, $receiver:ident) => {
            test_engine_state!(sender_engine_state, sender_outbox);
            test_engine_state!(receiver_engine_state, receiver_outbox);

            let mut sender_transmission_buffer = [0u8; 1024];
            let mut receiver_transmission_buffer = [0u8; 1024];
            let mut sender_authentication_buffer = [0u8; 1024];
            let mut receiver_authentication_buffer = [0u8; 1024];
            let mut sender_aggregation_buffer = [0u8; 64];
            let mut receiver_aggregation_buffer = [0u8; 64];
            let mut sender_aggregation_buffers = [AggregationBuffer::new(&mut sender_aggregation_buffer)];
            let mut receiver_aggregation_buffers = [AggregationBuffer::new(&mut receiver_aggregation_buffer)];
            let mut $sender: TestEngine<'_> = Engine::new(
                TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER),
                TestClock::default(),
                TestRandomNumberGenerator,
                TestCryptography,
                TestClientDataUnitLength,
                sender_engine_state,
                sender_outbox,
                &CLIENT_SERVICE_IDENTIFIERS,
                TestLowerLayer::new(),
                TestUser::new(),
                &mut sender_transmission_buffer,
                &mut sender_authentication_buffer,
                &mut sender_aggregation_buffers,
            );
            let mut $receiver: TestEngine<'_> = Engine::new(
                TestManagementInformationBase::new(REMOTE_ENGINE_IDENTIFIER),
                TestClock::default(),
                TestRandomNumberGenerator,
                TestCryptography,
                TestClientDataUnitLength,
                receiver_engine_state,
                receiver_outbox,
                &CLIENT_SERVICE_IDENTIFIERS,
                TestLowerLayer::new(),
                TestUser::new(),
                &mut receiver_transmission_buffer,
                &mut receiver_authentication_buffer,
                &mut receiver_aggregation_buffers,
            );

            assert_eq!(block_on($sender.start_transmission(REMOTE_ENGINE_IDENTIFIER)), Ok(()));
            assert_eq!(block_on($receiver.start_transmission(LOCAL_ENGINE_IDENTIFIER)), Ok(()));
        };
    }

    fn is_idle(engine: &TestEngine<'_>) -> bool {
        engine.engine_state.transmission_sessions.iter().all(|transmission_session| transmission_session.state.is_none())
            && engine.engine_state.reception_sessions.iter().all(|reception_session| reception_session.state.is_none())
            && engine.engine_state.queue.iter().all(|queue_entry| queue_entry.is_none())
    }

    #[test]
    fn transfers_a_red_block() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(block_on(sender.transmission_request(&TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        exchange(&mut sender, &mut receiver);

        assert!(sender.user.indications().eq([TestIndication::TransmissionSessionStart, TestIndication::InitialTransmissionCompletion, TestIndication::TransmissionSessionCompletion]));
        assert!(receiver.user.indications().eq([TestIndication::ReceptionSessionStart, TestIndication::RedPartReception { length: 40, end_of_block: true }]));
        assert_eq!(receiver.user.block[..40], block);
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn retransmits_lost_red_data() {
        test_engines!(sender, receiver);

        let block = block();

        sender.management_information_base.maximum_segment_length = 24;

        assert_eq!(block_on(sender.transmission_request(&TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));
        assert!(forward(&mut sender, &mut receiver, |index| index == 0) > 1);

        exchange(&mut sender, &mut receiver);

        assert!(sender.user.indications().eq([TestIndication::TransmissionSessionStart, TestIndication::InitialTransmissionCompletion, TestIndication::TransmissionSessionCompletion]));
        assert!(receiver.user.indications().eq([TestIndication::ReceptionSessionStart, TestIndication::RedPartReception { length: 40, end_of_block: true }]));
        assert_eq!(receiver.user.block[..40], block);
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn retransmits_a_lost_checkpoint_on_timer_expiration() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(block_on(sender.transmission_request(&TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));
        assert_eq!(forward(&mut sender, &mut receiver, |_| true), 1);

        sender.clock.now = Duration::from_secs(10);

        assert_eq!(block_on(sender.poll()), Ok(()));
        assert_eq!(sender.lower_layer.count, 1);

        exchange(&mut sender, &mut receiver);

        assert!(receiver.user.indications().eq([TestIndication::ReceptionSessionStart, TestIndication::RedPartReception { length: 40, end_of_block: true }]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn cancels_when_the_checkpoint_retransmission_limit_is_exceeded() {
        test_engines!(sender, receiver);

        let block = block();
        let session_identifier = SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 1);

        assert_eq!(block_on(sender.transmission_request(&TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        for seconds in 1..=3 {
            forward(&mut sender, &mut receiver, |_| true);

            sender.clock.now = Duration::from_secs(seconds * 10);

            assert_eq!(block_on(sender.poll()), Ok(()));
        }

        assert!(sender.user.indications().eq([
            TestIndication::TransmissionSessionStart,
            TestIndication::InitialTransmissionCompletion,
            TestIndication::TransmissionSessionCancellation { reason_code: ReasonCode::RetransmissionLimitExceeded },
        ]));

        exchange(&mut sender, &mut receiver);

        assert!(receiver.user.indications().eq([]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
        assert_eq!(sender.engine_state.transmission_session_index(session_identifier.session_number), None);
    }

    #[test]
    fn transfers_a_green_block() {
        test_engines!(sender, receiver);

        let block = block();

        sender.management_information_base.maximum_segment_length = 24;

        assert_eq!(block_on(sender.transmission_request(&TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 0).unwrap())), Ok(()));

        exchange(&mut sender, &mut receiver);

        assert!(sender.user.indications().eq([TestIndication::TransmissionSessionStart, TestIndication::InitialTransmissionCompletion, TestIndication::TransmissionSessionCompletion]));
        assert_eq!(receiver.user.indications().next(), Some(TestIndication::ReceptionSessionStart));
        assert_eq!(receiver.user.indications().last(), Some(TestIndication::GreenPartSegmentArrival { offset: 34, length: 6, end_of_block: true }));
        assert_eq!(receiver.user.block[..40], block);
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn cancels_a_session_to_an_unreachable_client_service() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(block_on(sender.transmission_request(&TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER + 2, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        exchange(&mut sender, &mut receiver);

        assert!(sender.user.indications().eq([
            TestIndication::TransmissionSessionStart,
            TestIndication::InitialTransmissionCompletion,
            TestIndication::TransmissionSessionCancellation { reason_code: ReasonCode::UnreachableClientService },
        ]));
        assert!(receiver.user.indications().eq([]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn cancels_a_transmission_at_the_request_of_the_client_service() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(block_on(sender.transmission_request(&TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        forward(&mut sender, &mut receiver, |_| true);

        assert_eq!(block_on(sender.cancel_transmission(&CancelTransmissionRequest::new(SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 1)))), Ok(()));

        exchange(&mut sender, &mut receiver);

        assert!(sender.user.indications().eq([TestIndication::TransmissionSessionStart, TestIndication::InitialTransmissionCompletion]));
        assert!(receiver.user.indications().eq([]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn holds_segments_until_transmission_starts() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(block_on(sender.stop_transmission(REMOTE_ENGINE_IDENTIFIER)), Ok(()));
        assert_eq!(block_on(sender.transmission_request(&TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));
        assert_eq!(sender.lower_layer.count, 0);
        assert_eq!(block_on(sender.start_transmission(REMOTE_ENGINE_IDENTIFIER)), Ok(()));
        assert_eq!(sender.lower_layer.count, 1);

        exchange(&mut sender, &mut receiver);

        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn discards_corrupt_segments() {
        test_engines!(sender, receiver);

        assert_eq!(block_on(receiver.segment_indication(&SegmentIndication::new(&[0xFF, 0x80], 1))), Ok(()));
        assert!(receiver.user.indications().eq([]));
        assert!(is_idle(&receiver));
        assert!(is_idle(&sender));
    }

    #[test]
    fn transfers_an_authenticated_red_block() {
        test_engines!(sender, receiver);

        let block = block();

        sender.management_information_base.use_authentication_when_sending = true;
        sender.management_information_base.require_authentication_on_incoming_sessions = true;
        sender.management_information_base.maximum_segment_length = 40;
        receiver.management_information_base.use_authentication_when_sending = true;
        receiver.management_information_base.require_authentication_on_incoming_sessions = true;

        assert_eq!(block_on(sender.transmission_request(&TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));
        assert!(sender.lower_layer.lengths[..sender.lower_layer.count].iter().all(|length| *length <= 40));

        exchange(&mut sender, &mut receiver);

        assert!(sender.user.indications().eq([TestIndication::TransmissionSessionStart, TestIndication::InitialTransmissionCompletion, TestIndication::TransmissionSessionCompletion]));
        assert!(receiver.user.indications().eq([TestIndication::ReceptionSessionStart, TestIndication::RedPartReception { length: 40, end_of_block: true }]));
        assert_eq!(receiver.user.block[..40], block);
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn discards_segments_that_fail_authentication() {
        test_engines!(sender, receiver);

        let block = block();

        sender.management_information_base.use_authentication_when_sending = true;

        assert_eq!(block_on(sender.transmission_request(&TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        let length = sender.lower_layer.lengths[0];

        sender.lower_layer.segments[0][length - 1] ^= 0xFF;
        forward(&mut sender, &mut receiver, |_| false);

        assert!(receiver.user.indications().eq([]));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn discards_unauthenticated_first_segments_when_authentication_is_required() {
        test_engines!(sender, receiver);

        let block = block();

        receiver.management_information_base.require_authentication_on_incoming_sessions = true;

        assert_eq!(block_on(sender.transmission_request(&TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        forward(&mut sender, &mut receiver, |_| false);

        assert!(receiver.user.indications().eq([]));
        assert!(is_idle(&receiver));
    }

    fn service_data_aggregation_request(client_service_identifier: u64, data: &[u8]) -> ServiceDataAggregationTransmissionRequest<'_> {
        ServiceDataAggregationTransmissionRequest::new(TransmissionRequest::new(client_service_identifier, REMOTE_ENGINE_IDENTIFIER, data, data.len()).unwrap()).unwrap()
    }

    #[test]
    fn aggregates_client_data_units_until_the_size_threshold_is_reached() {
        test_engines!(sender, receiver);

        sender.management_information_base.service_data_aggregation_aggregation_size = 8;

        assert_eq!(block_on(sender.service_data_aggregation_transmission_request(&service_data_aggregation_request(1, &[2, 0xA, 0xB]))), Ok(()));
        assert_eq!(sender.lower_layer.count, 0);
        assert_eq!(block_on(sender.service_data_aggregation_transmission_request(&service_data_aggregation_request(4, &[3, 0xC, 0xD, 0xE]))), Ok(()));
        assert_eq!(sender.lower_layer.count, 1);

        exchange(&mut sender, &mut receiver);

        assert!(sender.user.indications().eq([
            TestIndication::TransmissionSessionStart,
            TestIndication::ServiceDataAggregationInitialTransmissionCompletion { client_service_identifier: 1 },
            TestIndication::ServiceDataAggregationInitialTransmissionCompletion { client_service_identifier: 4 },
            TestIndication::ServiceDataAggregationTransmissionSessionCompletion { client_service_identifier: 1 },
            TestIndication::ServiceDataAggregationTransmissionSessionCompletion { client_service_identifier: 4 },
        ]));
        assert!(receiver.user.indications().eq([
            TestIndication::ReceptionSessionStart,
            TestIndication::ServiceDataAggregationRedPartReception { client_service_identifier: 1, length: 3 },
            TestIndication::ServiceDataAggregationRedPartReception { client_service_identifier: 4, length: 4 },
        ]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn submits_aggregated_client_data_units_when_the_time_threshold_is_exceeded() {
        test_engines!(sender, receiver);

        assert_eq!(block_on(sender.service_data_aggregation_transmission_request(&service_data_aggregation_request(1, &[1, 0xA]))), Ok(()));

        sender.clock.now = Duration::from_secs(1);

        assert_eq!(block_on(sender.poll()), Ok(()));
        assert_eq!(sender.lower_layer.count, 0);

        sender.clock.now = Duration::from_millis(1001);

        assert_eq!(block_on(sender.poll()), Ok(()));
        assert_eq!(sender.lower_layer.count, 1);

        exchange(&mut sender, &mut receiver);

        assert!(receiver.user.indications().eq([TestIndication::ReceptionSessionStart, TestIndication::ServiceDataAggregationRedPartReception { client_service_identifier: 1, length: 2 }]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn notifies_each_client_of_a_cancelled_aggregated_transmission() {
        test_engines!(sender, receiver);

        sender.management_information_base.service_data_aggregation_aggregation_size = 1;
        receiver.client_service_identifiers = &[CLIENT_SERVICE_IDENTIFIER];

        assert_eq!(block_on(sender.service_data_aggregation_transmission_request(&service_data_aggregation_request(1, &[1, 0xA]))), Ok(()));

        exchange(&mut sender, &mut receiver);

        assert!(sender.user.indications().eq([
            TestIndication::TransmissionSessionStart,
            TestIndication::ServiceDataAggregationInitialTransmissionCompletion { client_service_identifier: 1 },
            TestIndication::ServiceDataAggregationTransmissionSessionCancellation {
                client_service_identifier: 1,
                reason_code: ReasonCode::UnreachableClientService,
            },
        ]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn rejects_client_data_units_beyond_the_aggregation_buffer() {
        test_engines!(sender, receiver);

        assert_eq!(
            block_on(sender.service_data_aggregation_transmission_request(&service_data_aggregation_request(1, &[0; 64]))),
            Err(EngineError::ServiceDataAggregationError(ServiceDataAggregationError::AggregationBufferFull))
        );
        assert!(is_idle(&receiver));
    }
}
