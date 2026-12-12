pub mod asynchronous_message_service;
pub mod module;
pub mod transport_service;

#[cfg(test)]
pub(crate) mod test {
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;
    use core::time::Duration;

    use ccsds_io_rs::sender::Sender;

    use crate::function::module_state::NotedAssertion;
    use crate::function::module_state::NotedModule;
    use crate::function::module_state::PendingQuery;
    use crate::function::module_state::module_state::ModuleState;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
    use crate::service::asynchronous_message_service::message_indication::MessageIndication;
    use crate::service::asynchronous_message_service::publish_request::PublishRequest;
    use crate::service::asynchronous_message_service::query_indication::QueryIndication;
    use crate::service::asynchronous_message_service::query_request::QueryRequest;
    use crate::service::asynchronous_message_service::reply_indication::ReplyIndication;
    use crate::service::asynchronous_message_service::reply_request::ReplyRequest;
    use crate::service::asynchronous_message_service::send_request::SendRequest;
    use crate::service::module::Clock;
    use crate::service::module::module::Module;
    use crate::service::transport_service::TransportIndication;
    use crate::service::transport_service::TransportRequest;

    pub(crate) const TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM: usize = 128;

    pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    pub(crate) struct TestClock {
        pub(crate) now: Duration,
    }

    impl Clock for TestClock {
        fn now(&self) -> Duration {
            self.now
        }
    }

    pub(crate) struct RecordingLowerLayer {
        pub(crate) transport_service_data_units: [[u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM]; 4],
        pub(crate) lengths: [usize; 4],
        pub(crate) addresses: [u32; 4],
        pub(crate) flow_labels: [u8; 4],
        pub(crate) count: usize,
        pub(crate) failing: bool,
    }

    impl RecordingLowerLayer {
        pub(crate) fn new() -> Self {
            Self {
                transport_service_data_units: [[0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM]; 4],
                lengths: [0; 4],
                addresses: [0; 4],
                flow_labels: [0; 4],
                count: 0,
                failing: false,
            }
        }

        pub(crate) fn transport_service_data_unit(&self, index: usize) -> &[u8] {
            &self.transport_service_data_units[index][..self.lengths[index]]
        }
    }

    impl<'p> Sender<TransportRequest<'p, u32>> for RecordingLowerLayer {
        type Error = ();

        async fn send(&mut self, transport_request: &TransportRequest<'p, u32>) -> Result<(), Self::Error> {
            if self.failing {
                return Err(());
            }

            let length = transport_request.transport_service_data_unit.len();

            self.transport_service_data_units[self.count][..length].copy_from_slice(transport_request.transport_service_data_unit);
            self.lengths[self.count] = length;
            self.addresses[self.count] = transport_request.destination_transport_service_address;
            self.flow_labels[self.count] = transport_request.flow_label;
            self.count += 1;

            Ok(())
        }
    }

    #[derive(Default)]
    pub(crate) struct RecordingUser {
        pub(crate) faults: [Option<FaultExpression>; 4],
        pub(crate) fault_count: usize,
        pub(crate) message_count: usize,
        pub(crate) query_count: usize,
        pub(crate) reply_count: usize,
        pub(crate) source_module_number: u8,
        pub(crate) subject_number: i16,
        pub(crate) context: u32,
        pub(crate) application_data: [u8; 16],
        pub(crate) application_data_length: usize,
    }

    impl RecordingUser {
        fn record(&mut self, source_module_number: u8, subject_number: i16, context: u32, application_data: Option<&[u8]>) {
            let application_data = application_data.unwrap_or(&[]);

            self.source_module_number = source_module_number;
            self.subject_number = subject_number;
            self.context = context;
            self.application_data[..application_data.len()].copy_from_slice(application_data);
            self.application_data_length = application_data.len();
        }
    }

    impl Sender<FaultIndication> for RecordingUser {
        type Error = ();

        async fn send(&mut self, fault_indication: &FaultIndication) -> Result<(), Self::Error> {
            self.faults[self.fault_count] = Some(fault_indication.fault_expression);
            self.fault_count += 1;

            Ok(())
        }
    }

    impl<'p> Sender<MessageIndication<'p>> for RecordingUser {
        type Error = ();

        async fn send(&mut self, message_indication: &MessageIndication<'p>) -> Result<(), Self::Error> {
            self.record(message_indication.module_number_of_source, message_indication.subject_number, message_indication.context.unwrap_or(0), message_indication.application_data);
            self.message_count += 1;

            Ok(())
        }
    }

    impl<'p> Sender<QueryIndication<'p>> for RecordingUser {
        type Error = ();

        async fn send(&mut self, query_indication: &QueryIndication<'p>) -> Result<(), Self::Error> {
            self.record(query_indication.module_number_of_source, query_indication.subject_number, query_indication.context, query_indication.application_data);
            self.query_count += 1;

            Ok(())
        }
    }

    impl<'p> Sender<ReplyIndication<'p>> for RecordingUser {
        type Error = ();

        async fn send(&mut self, reply_indication: &ReplyIndication<'p>) -> Result<(), Self::Error> {
            self.record(reply_indication.module_number_of_source, reply_indication.subject_number, reply_indication.context, reply_indication.application_data);
            self.reply_count += 1;

            Ok(())
        }
    }

    pub(crate) struct Pools {
        pub(crate) noted_modules: [Option<NotedModule<u32>>; 4],
        pub(crate) noted_subscriptions: [Option<NotedAssertion>; 4],
        pub(crate) noted_invitations: [Option<NotedAssertion>; 4],
        pub(crate) pending_queries: [Option<PendingQuery>; 2],
        pub(crate) transmission_buffer: [u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM],
        pub(crate) envelope_buffer: [u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM],
        pub(crate) reception_buffer: [u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM],
    }

    impl Pools {
        pub(crate) fn new() -> Self {
            Self {
                noted_modules: [const { None }; 4],
                noted_subscriptions: [None; 4],
                noted_invitations: [None; 4],
                pending_queries: [None; 2],
                transmission_buffer: [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM],
                envelope_buffer: [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM],
                reception_buffer: [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM],
            }
        }

        pub(crate) fn module(&mut self, module_number: u8, checksum_flag: bool) -> Module<'_, TestManagementInformationBase, TestClock, u32, RecordingLowerLayer, RecordingUser> {
            let module_state = ModuleState::new(0, module_number, 3, &mut self.noted_modules, &mut self.noted_subscriptions, &mut self.noted_invitations, &mut self.pending_queries);

            Module::new(TestManagementInformationBase, TestClock { now: Duration::ZERO }, module_state, checksum_flag, RecordingLowerLayer::new(), RecordingUser::default(), &mut self.transmission_buffer, &mut self.envelope_buffer, &mut self.reception_buffer)
        }
    }

    #[test]
    fn exchanges_messages_between_modules() {
        let mut first_pools = Pools::new();
        let mut second_pools = Pools::new();

        first_pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        first_pools.noted_invitations[0] = Some(noted_assertion(2, 0));
        first_pools.noted_subscriptions[0] = Some(noted_assertion(2, 6));
        second_pools.noted_modules[0] = Some(noted_module(0, 1, 3));
        second_pools.noted_invitations[0] = Some(noted_assertion(1, 0));

        let mut first_module = first_pools.module(1, true);
        let mut second_module = second_pools.module(2, false);

        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 2, Some(&[1, 2]), Some(3)).unwrap();

        assert_eq!(block_on(first_module.send(&send_request)), Ok(()));
        assert_eq!(first_module.lower_layer.addresses[0], 200);

        let transport_indication = TransportIndication::new(first_module.lower_layer.transport_service_data_unit(0), 100u32, 6);

        assert_eq!(block_on(second_module.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(second_module.user.message_count, 1);
        assert_eq!(second_module.user.source_module_number, 1);
        assert_eq!(second_module.user.context, 3);
        assert_eq!(&second_module.user.application_data[..second_module.user.application_data_length], &[1, 2]);

        let publish_request = PublishRequest::new(6, None, None, 1, Some(&[7]), None).unwrap();

        assert_eq!(block_on(first_module.send(&publish_request)), Ok(()));

        let transport_indication = TransportIndication::new(first_module.lower_layer.transport_service_data_unit(1), 100u32, 6);

        assert_eq!(block_on(second_module.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(second_module.user.message_count, 2);
        assert_eq!(second_module.user.subject_number, 6);

        let query_request = QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 1, Some(&[8]), None, 11).unwrap();

        assert_eq!(block_on(first_module.send(&query_request)), Ok(()));

        let transport_indication = TransportIndication::new(first_module.lower_layer.transport_service_data_unit(2), 100u32, 6);

        assert_eq!(block_on(second_module.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(second_module.user.query_count, 1);
        assert_eq!(second_module.user.context, 11);

        let reply_request = ReplyRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 1, 5, None, None, 1, Some(&[9]), 11).unwrap();

        assert_eq!(block_on(second_module.send(&reply_request)), Ok(()));
        assert_eq!(second_module.lower_layer.addresses[0], 100);
        assert!(first_module.module_state.is_pending_query(11));

        let transport_indication = TransportIndication::new(second_module.lower_layer.transport_service_data_unit(0), 200u32, 6);

        assert_eq!(block_on(first_module.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(first_module.user.reply_count, 1);
        assert_eq!(&first_module.user.application_data[..first_module.user.application_data_length], &[9]);
        assert!(!first_module.module_state.is_pending_query(11));
        assert_eq!(first_module.user.fault_count, 0);
        assert_eq!(second_module.user.fault_count, 0);
    }
}
