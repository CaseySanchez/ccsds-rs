pub mod engine;
pub mod licklider_transmission_protocol_service;
pub mod service_data_aggregation_service;
pub mod underlying_communication_protocol_service;

#[cfg(test)]
pub(crate) mod test {
    use core::time::Duration;

    use crate::function::service_data_aggregation::CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION;
    use crate::function::service_data_aggregation::ServiceDataAggregationError;
    use crate::function::test::CLIENT_SERVICE_IDENTIFIER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::TestClientDataUnitLength;
    use crate::function::test::TestCryptography;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRandomNumberGenerator;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::service::engine::Clock;
    use crate::service::engine::EngineError;
    use crate::service::engine::EngineOutput;
    use crate::service::engine::engine::Engine;
    use crate::service::engine::engine::EngineOutputs;
    use crate::service::licklider_transmission_protocol_service::Indication;
    use crate::service::licklider_transmission_protocol_service::cancel_transmission_request::CancelTransmissionRequest;
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
    use crate::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;

    const SEGMENT_CAPACITY: usize = 32;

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
    pub(crate) struct Loopback {
        pub(crate) segments: [[u8; 1024]; SEGMENT_CAPACITY],
        pub(crate) lengths: [usize; SEGMENT_CAPACITY],
        pub(crate) count: usize,
    }

    impl Loopback {
        pub(crate) fn new() -> Self {
            Self {
                segments: [[0; 1024]; SEGMENT_CAPACITY],
                lengths: [0; SEGMENT_CAPACITY],
                count: 0,
            }
        }

        pub(crate) fn store(&mut self, segment: &[u8]) {
            self.segments[self.count][..segment.len()].copy_from_slice(segment);
            self.lengths[self.count] = segment.len();
            self.count += 1;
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
    pub(crate) struct Recorder {
        pub(crate) indications: [Option<TestIndication>; SEGMENT_CAPACITY],
        pub(crate) count: usize,
        pub(crate) block: [u8; 64],
        #[cfg(feature = "async")]
        pub(crate) provider_errors: usize,
    }

    impl Recorder {
        pub(crate) fn new() -> Self {
            Self {
                indications: [None; SEGMENT_CAPACITY],
                count: 0,
                block: [0; 64],
                #[cfg(feature = "async")]
                provider_errors: 0,
            }
        }

        pub(crate) fn record(&mut self, client_service_identifier: Option<u64>, indication: Indication<'_>) {
            let test_indication = match (client_service_identifier, indication) {
                (None, Indication::TransmissionSessionStartIndication(_)) => TestIndication::TransmissionSessionStart,
                (None, Indication::ReceptionSessionStartIndication(_)) => TestIndication::ReceptionSessionStart,
                (None, Indication::GreenPartSegmentArrivalIndication(indication)) => {
                    let green_part_start = indication.offset as usize;
                    let green_part_end = green_part_start + indication.green_part_bytes.len();

                    self.block[green_part_start..green_part_end].copy_from_slice(indication.green_part_bytes);

                    TestIndication::GreenPartSegmentArrival {
                        offset: indication.offset,
                        length: indication.green_part_bytes.len(),
                        end_of_block: indication.end_of_block,
                    }
                },
                (None, Indication::RedPartReceptionIndication(indication)) => {
                    self.block[..indication.red_part_bytes.len()].copy_from_slice(indication.red_part_bytes);

                    TestIndication::RedPartReception {
                        length: indication.red_part_bytes.len(),
                        end_of_block: indication.end_of_block,
                    }
                },
                (None, Indication::InitialTransmissionCompletionIndication(_)) => TestIndication::InitialTransmissionCompletion,
                (None, Indication::TransmissionSessionCompletionIndication(_)) => TestIndication::TransmissionSessionCompletion,
                (None, Indication::TransmissionSessionCancellationIndication(indication)) => TestIndication::TransmissionSessionCancellation { reason_code: indication.reason_code },
                (None, Indication::ReceptionSessionCancellationIndication(indication)) => TestIndication::ReceptionSessionCancellation { reason_code: indication.reason_code },
                (Some(client_service_identifier), Indication::RedPartReceptionIndication(indication)) => TestIndication::ServiceDataAggregationRedPartReception {
                    client_service_identifier,
                    length: indication.red_part_bytes.len(),
                },
                (Some(client_service_identifier), Indication::InitialTransmissionCompletionIndication(_)) => TestIndication::ServiceDataAggregationInitialTransmissionCompletion { client_service_identifier },
                (Some(client_service_identifier), Indication::TransmissionSessionCompletionIndication(_)) => TestIndication::ServiceDataAggregationTransmissionSessionCompletion { client_service_identifier },
                (Some(client_service_identifier), Indication::TransmissionSessionCancellationIndication(indication)) => TestIndication::ServiceDataAggregationTransmissionSessionCancellation {
                    client_service_identifier,
                    reason_code: indication.reason_code,
                },
                (Some(client_service_identifier), Indication::ReceptionSessionCancellationIndication(indication)) => TestIndication::ServiceDataAggregationReceptionSessionCancellation {
                    client_service_identifier,
                    reason_code: indication.reason_code,
                },
                (Some(_), indication) => panic!("{indication:?}"),
            };

            self.indications[self.count] = Some(test_indication);
            self.count += 1;
        }

        pub(crate) fn indications(&self) -> impl Iterator<Item = TestIndication> + '_ {
            self.indications[..self.count].iter().flatten().copied()
        }
    }

    pub(crate) type TestEngine<'s> = Engine<'s, TestManagementInformationBase, TestClock, TestRandomNumberGenerator, TestCryptography, TestClientDataUnitLength>;

    pub(crate) type TestEngineOutputs<'e, 's, 'a> = EngineOutputs<'e, 's, 'a, TestManagementInformationBase, TestClock, TestRandomNumberGenerator, TestCryptography, TestClientDataUnitLength>;

    pub(crate) fn drain(mut engine_outputs: TestEngineOutputs<'_, '_, '_>, loopback: &mut Loopback, recorder: &mut Recorder) -> Result<(), EngineError> {
        loop {
            match engine_outputs.poll() {
                Ok(Some(EngineOutput::SegmentRequest(segment_request))) => loopback.store(segment_request.segment),
                Ok(Some(EngineOutput::Indication(indication))) => recorder.record(None, indication),
                Ok(Some(EngineOutput::ServiceDataAggregationIndication(indication))) => recorder.record(Some(indication.service_access_point.client_service_identifier), indication.indication),
                Ok(None) => return Ok(()),
                Err(engine_error) => return Err(engine_error),
            }
        }
    }

    pub(crate) struct TestNode<'s> {
        pub(crate) engine: TestEngine<'s>,
        pub(crate) loopback: Loopback,
        pub(crate) recorder: Recorder,
    }

    macro_rules! request {
        ($node:ident . $method:ident ( $($argument:expr),* )) => {
            crate::service::test::drain($node.engine.$method($($argument),*), &mut $node.loopback, &mut $node.recorder)
        };
    }

    pub(crate) use request;

    pub(crate) const CLIENT_SERVICE_IDENTIFIERS: [u64; 2] = [CLIENT_SERVICE_IDENTIFIER, CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION];

    pub(crate) fn forward(from: &mut TestNode<'_>, to: &mut TestNode<'_>, mut lost: impl FnMut(usize) -> bool) -> usize {
        let source_address = from.engine.management_information_base.local_engine_identifier as u16;
        let count = from.loopback.count;

        for index in 0..count {
            let length = from.loopback.lengths[index];

            if !lost(index) {
                assert_eq!(request!(to.receive(&from.loopback.segments[index][..length], source_address)), Ok(()));
            }
        }

        from.loopback.count = 0;

        count
    }

    fn exchange(sender: &mut TestNode<'_>, receiver: &mut TestNode<'_>) {
        while forward(sender, receiver, |_| false) + forward(receiver, sender, |_| false) > 0 {}
    }

    pub(crate) fn block() -> [u8; 40] {
        let mut block = [0u8; 40];

        for (index, octet) in block.iter_mut().enumerate() {
            *octet = index as u8;
        }

        block
    }

    macro_rules! test_engines {
        ($sender:ident, $receiver:ident) => {
            crate::function::test::test_engine_state!(sender_engine_state, sender_outbox);
            crate::function::test::test_engine_state!(receiver_engine_state, receiver_outbox);

            let mut sender_transmission_buffer = [0u8; 1024];
            let mut receiver_transmission_buffer = [0u8; 1024];
            let mut sender_authentication_buffer = [0u8; 1024];
            let mut receiver_authentication_buffer = [0u8; 1024];
            let mut sender_aggregation_buffer = [0u8; 64];
            let mut receiver_aggregation_buffer = [0u8; 64];
            let mut sender_aggregation_buffers = [crate::function::service_data_aggregation::AggregationBuffer::new(&mut sender_aggregation_buffer)];
            let mut receiver_aggregation_buffers = [crate::function::service_data_aggregation::AggregationBuffer::new(&mut receiver_aggregation_buffer)];
            let mut $sender = crate::service::test::TestNode {
                engine: crate::service::engine::engine::Engine::new(
                crate::function::test::TestManagementInformationBase::new(crate::function::test::LOCAL_ENGINE_IDENTIFIER),
                crate::service::test::TestClock::default(),
                crate::function::test::TestRandomNumberGenerator,
                crate::function::test::TestCryptography,
                crate::function::test::TestClientDataUnitLength,
                sender_engine_state,
                sender_outbox,
                &crate::service::test::CLIENT_SERVICE_IDENTIFIERS,
                &mut sender_transmission_buffer,
                &mut sender_authentication_buffer,
                &mut sender_aggregation_buffers,
            ),
                loopback: crate::service::test::Loopback::new(),
                recorder: crate::service::test::Recorder::new(),
            };

            let mut $receiver = crate::service::test::TestNode {
                engine: crate::service::engine::engine::Engine::new(
                crate::function::test::TestManagementInformationBase::new(crate::function::test::REMOTE_ENGINE_IDENTIFIER),
                crate::service::test::TestClock::default(),
                crate::function::test::TestRandomNumberGenerator,
                crate::function::test::TestCryptography,
                crate::function::test::TestClientDataUnitLength,
                receiver_engine_state,
                receiver_outbox,
                &crate::service::test::CLIENT_SERVICE_IDENTIFIERS,
                &mut receiver_transmission_buffer,
                &mut receiver_authentication_buffer,
                &mut receiver_aggregation_buffers,
            ),
                loopback: crate::service::test::Loopback::new(),
                recorder: crate::service::test::Recorder::new(),
            };

            assert_eq!(crate::service::test::request!($sender.start_transmission(crate::function::test::REMOTE_ENGINE_IDENTIFIER)), Ok(()));
            assert_eq!(crate::service::test::request!($receiver.start_transmission(crate::function::test::LOCAL_ENGINE_IDENTIFIER)), Ok(()));
        };
    }

    pub(crate) use test_engines;

    pub(crate) fn is_idle(node: &TestNode<'_>) -> bool {
        let engine = &node.engine;

        engine.engine_state.transmission_sessions.iter().all(|transmission_session| transmission_session.state.is_none())
            && engine.engine_state.reception_sessions.iter().all(|reception_session| reception_session.state.is_none())
            && engine.engine_state.queue.iter().all(|queue_entry| queue_entry.is_none())
    }

    #[test]
    fn transfers_a_red_block() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.transmission_request(TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        exchange(&mut sender, &mut receiver);

        assert!(sender.recorder.indications().eq([TestIndication::TransmissionSessionStart, TestIndication::InitialTransmissionCompletion, TestIndication::TransmissionSessionCompletion]));
        assert!(receiver.recorder.indications().eq([TestIndication::ReceptionSessionStart, TestIndication::RedPartReception { length: 40, end_of_block: true }]));
        assert_eq!(receiver.recorder.block[..40], block);
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn retransmits_lost_red_data() {
        test_engines!(sender, receiver);

        let block = block();

        sender.engine.management_information_base.maximum_segment_length = 24;

        assert_eq!(request!(sender.transmission_request(TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));
        assert!(forward(&mut sender, &mut receiver, |index| index == 0) > 1);

        exchange(&mut sender, &mut receiver);

        assert!(sender.recorder.indications().eq([TestIndication::TransmissionSessionStart, TestIndication::InitialTransmissionCompletion, TestIndication::TransmissionSessionCompletion]));
        assert!(receiver.recorder.indications().eq([TestIndication::ReceptionSessionStart, TestIndication::RedPartReception { length: 40, end_of_block: true }]));
        assert_eq!(receiver.recorder.block[..40], block);
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn retransmits_a_lost_checkpoint_on_timer_expiration() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.transmission_request(TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));
        assert_eq!(forward(&mut sender, &mut receiver, |_| true), 1);

        sender.engine.clock.now = Duration::from_secs(10);

        assert_eq!(request!(sender.expire_timers()), Ok(()));
        assert_eq!(sender.loopback.count, 1);

        exchange(&mut sender, &mut receiver);

        assert!(receiver.recorder.indications().eq([TestIndication::ReceptionSessionStart, TestIndication::RedPartReception { length: 40, end_of_block: true }]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn cancels_when_the_checkpoint_retransmission_limit_is_exceeded() {
        test_engines!(sender, receiver);

        let block = block();
        let session_identifier = SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 1);

        assert_eq!(request!(sender.transmission_request(TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        for seconds in 1..=3 {
            forward(&mut sender, &mut receiver, |_| true);

            sender.engine.clock.now = Duration::from_secs(seconds * 10);

            assert_eq!(request!(sender.expire_timers()), Ok(()));
        }

        assert!(sender.recorder.indications().eq([
            TestIndication::TransmissionSessionStart,
            TestIndication::InitialTransmissionCompletion,
            TestIndication::TransmissionSessionCancellation { reason_code: ReasonCode::RetransmissionLimitExceeded },
        ]));

        exchange(&mut sender, &mut receiver);

        assert!(receiver.recorder.indications().eq([]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
        assert_eq!(sender.engine.engine_state.transmission_session_index(session_identifier.session_number), None);
    }

    #[test]
    fn transfers_a_green_block() {
        test_engines!(sender, receiver);

        let block = block();

        sender.engine.management_information_base.maximum_segment_length = 24;

        assert_eq!(request!(sender.transmission_request(TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 0).unwrap())), Ok(()));

        exchange(&mut sender, &mut receiver);

        assert!(sender.recorder.indications().eq([TestIndication::TransmissionSessionStart, TestIndication::InitialTransmissionCompletion, TestIndication::TransmissionSessionCompletion]));
        assert_eq!(receiver.recorder.indications().next(), Some(TestIndication::ReceptionSessionStart));
        assert_eq!(receiver.recorder.indications().last(), Some(TestIndication::GreenPartSegmentArrival { offset: 34, length: 6, end_of_block: true }));
        assert_eq!(receiver.recorder.block[..40], block);
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn cancels_a_session_to_an_unreachable_client_service() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.transmission_request(TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER + 2, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        exchange(&mut sender, &mut receiver);

        assert!(sender.recorder.indications().eq([
            TestIndication::TransmissionSessionStart,
            TestIndication::InitialTransmissionCompletion,
            TestIndication::TransmissionSessionCancellation { reason_code: ReasonCode::UnreachableClientService },
        ]));
        assert!(receiver.recorder.indications().eq([]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn cancels_a_transmission_at_the_request_of_the_client_service() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.transmission_request(TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        forward(&mut sender, &mut receiver, |_| true);

        assert_eq!(request!(sender.cancel_transmission_request(CancelTransmissionRequest::new(SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 1)))), Ok(()));

        exchange(&mut sender, &mut receiver);

        assert!(sender.recorder.indications().eq([TestIndication::TransmissionSessionStart, TestIndication::InitialTransmissionCompletion]));
        assert!(receiver.recorder.indications().eq([]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn holds_segments_until_transmission_starts() {
        test_engines!(sender, receiver);

        let block = block();

        assert_eq!(request!(sender.stop_transmission(REMOTE_ENGINE_IDENTIFIER)), Ok(()));
        assert_eq!(request!(sender.transmission_request(TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));
        assert_eq!(sender.loopback.count, 0);
        assert_eq!(request!(sender.start_transmission(REMOTE_ENGINE_IDENTIFIER)), Ok(()));
        assert_eq!(sender.loopback.count, 1);

        exchange(&mut sender, &mut receiver);

        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn discards_corrupt_segments() {
        test_engines!(sender, receiver);

        assert_eq!(request!(receiver.receive(&[0xFF, 0x80], 1)), Ok(()));
        assert!(receiver.recorder.indications().eq([]));
        assert!(is_idle(&receiver));
        assert!(is_idle(&sender));
    }

    #[test]
    fn transfers_an_authenticated_red_block() {
        test_engines!(sender, receiver);

        let block = block();

        sender.engine.management_information_base.use_authentication_when_sending = true;
        sender.engine.management_information_base.require_authentication_on_incoming_sessions = true;
        sender.engine.management_information_base.maximum_segment_length = 40;
        receiver.engine.management_information_base.use_authentication_when_sending = true;
        receiver.engine.management_information_base.require_authentication_on_incoming_sessions = true;

        assert_eq!(request!(sender.transmission_request(TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));
        assert!(sender.loopback.lengths[..sender.loopback.count].iter().all(|length| *length <= 40));

        exchange(&mut sender, &mut receiver);

        assert!(sender.recorder.indications().eq([TestIndication::TransmissionSessionStart, TestIndication::InitialTransmissionCompletion, TestIndication::TransmissionSessionCompletion]));
        assert!(receiver.recorder.indications().eq([TestIndication::ReceptionSessionStart, TestIndication::RedPartReception { length: 40, end_of_block: true }]));
        assert_eq!(receiver.recorder.block[..40], block);
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn discards_segments_that_fail_authentication() {
        test_engines!(sender, receiver);

        let block = block();

        sender.engine.management_information_base.use_authentication_when_sending = true;

        assert_eq!(request!(sender.transmission_request(TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        let length = sender.loopback.lengths[0];

        sender.loopback.segments[0][length - 1] ^= 0xFF;
        forward(&mut sender, &mut receiver, |_| false);

        assert!(receiver.recorder.indications().eq([]));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn discards_unauthenticated_first_segments_when_authentication_is_required() {
        test_engines!(sender, receiver);

        let block = block();

        receiver.engine.management_information_base.require_authentication_on_incoming_sessions = true;

        assert_eq!(request!(sender.transmission_request(TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &block, 40).unwrap())), Ok(()));

        forward(&mut sender, &mut receiver, |_| false);

        assert!(receiver.recorder.indications().eq([]));
        assert!(is_idle(&receiver));
    }

    fn service_data_aggregation_request(client_service_identifier: u64, data: &[u8]) -> ServiceDataAggregationTransmissionRequest<&[u8]> {
        ServiceDataAggregationTransmissionRequest::new(TransmissionRequest::new(client_service_identifier, REMOTE_ENGINE_IDENTIFIER, data, data.len()).unwrap()).unwrap()
    }

    #[test]
    fn aggregates_client_data_units_until_the_size_threshold_is_reached() {
        test_engines!(sender, receiver);

        sender.engine.management_information_base.service_data_aggregation_aggregation_size = 8;

        assert_eq!(request!(sender.service_data_aggregation_transmission_request(service_data_aggregation_request(1, &[2, 0xA, 0xB]))), Ok(()));
        assert_eq!(sender.loopback.count, 0);
        assert_eq!(request!(sender.service_data_aggregation_transmission_request(service_data_aggregation_request(4, &[3, 0xC, 0xD, 0xE]))), Ok(()));
        assert_eq!(sender.loopback.count, 1);

        exchange(&mut sender, &mut receiver);

        assert!(sender.recorder.indications().eq([
            TestIndication::TransmissionSessionStart,
            TestIndication::ServiceDataAggregationInitialTransmissionCompletion { client_service_identifier: 1 },
            TestIndication::ServiceDataAggregationInitialTransmissionCompletion { client_service_identifier: 4 },
            TestIndication::ServiceDataAggregationTransmissionSessionCompletion { client_service_identifier: 1 },
            TestIndication::ServiceDataAggregationTransmissionSessionCompletion { client_service_identifier: 4 },
        ]));
        assert!(receiver.recorder.indications().eq([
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

        assert_eq!(request!(sender.service_data_aggregation_transmission_request(service_data_aggregation_request(1, &[1, 0xA]))), Ok(()));

        sender.engine.clock.now = Duration::from_secs(1);

        assert_eq!(request!(sender.expire_timers()), Ok(()));
        assert_eq!(sender.loopback.count, 0);

        sender.engine.clock.now = Duration::from_millis(1001);

        assert_eq!(request!(sender.expire_timers()), Ok(()));
        assert_eq!(sender.loopback.count, 1);

        exchange(&mut sender, &mut receiver);

        assert!(receiver.recorder.indications().eq([TestIndication::ReceptionSessionStart, TestIndication::ServiceDataAggregationRedPartReception { client_service_identifier: 1, length: 2 }]));
        assert!(is_idle(&sender));
        assert!(is_idle(&receiver));
    }

    #[test]
    fn notifies_each_client_of_a_canceled_aggregated_transmission() {
        test_engines!(sender, receiver);

        sender.engine.management_information_base.service_data_aggregation_aggregation_size = 1;
        receiver.engine.client_service_identifiers = &[CLIENT_SERVICE_IDENTIFIER];

        assert_eq!(request!(sender.service_data_aggregation_transmission_request(service_data_aggregation_request(1, &[1, 0xA]))), Ok(()));

        exchange(&mut sender, &mut receiver);

        assert!(sender.recorder.indications().eq([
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
            request!(sender.service_data_aggregation_transmission_request(service_data_aggregation_request(1, &[0; 64]))),
            Err(EngineError::ServiceDataAggregationError(ServiceDataAggregationError::AggregationBufferFull))
        );
        assert!(is_idle(&receiver));
    }
}
