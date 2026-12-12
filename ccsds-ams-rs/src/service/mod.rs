pub mod asynchronous_message_service;
pub mod configuration_server;
pub mod module;
pub mod registrar;
pub mod remote_ams_gateway;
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

    use crate::function::MetaAmsConfiguration;
    use crate::function::MetaAmsIndication;
    use crate::function::Outbox;
    use crate::function::Transmission;
    use crate::function::configuration_server_state::NotedCellRegistrar;
    use crate::function::receive_meta_ams_protocol_data_unit;
    use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
    use crate::function::meta_ams_module_state::RegistrationState;
    use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
    use crate::function::module_state::NotedAssertion;
    use crate::function::registrar_state::NotedRegistrar;
    use crate::function::registrar_state::RegisteredModule;
    use crate::function::registrar_state::RegistrarStatus;
    use crate::function::registrar_state::registrar_state::RegistrarState;
    use crate::function::test::BEST_EFFORT;
    use crate::function::test::VENTURE_NUMBER;
    use crate::function::module_state::NotedModule;
    use crate::function::module_state::PendingQuery;
    use crate::function::module_state::module_state::ModuleState;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::service::asynchronous_message_service::DeliveryPointSpecification;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::assert_invitation_indication::AssertInvitationIndication;
    use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;
    use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
    use crate::service::asynchronous_message_service::cancel_invitation_indication::CancelInvitationIndication;
    use crate::service::asynchronous_message_service::cancel_subscription_indication::CancelSubscriptionIndication;
    use crate::service::asynchronous_message_service::cancel_subscription_request::CancelSubscriptionRequest;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
    use crate::service::asynchronous_message_service::message_indication::MessageIndication;
    use crate::service::asynchronous_message_service::module_is_dead_indication::ModuleIsDeadIndication;
    use crate::service::asynchronous_message_service::publish_request::PublishRequest;
    use crate::service::asynchronous_message_service::query_indication::QueryIndication;
    use crate::service::asynchronous_message_service::query_request::QueryRequest;
    use crate::service::asynchronous_message_service::register_indication::RegisterIndication;
    use crate::service::asynchronous_message_service::register_request::RegisterRequest;
    use crate::service::asynchronous_message_service::reply_indication::ReplyIndication;
    use crate::service::asynchronous_message_service::reply_request::ReplyRequest;
    use crate::service::asynchronous_message_service::send_request::SendRequest;
    use crate::service::asynchronous_message_service::unregister_indication::UnregisterIndication;
    use crate::service::asynchronous_message_service::unregister_request::UnregisterRequest;
    use crate::service::configuration_server::configuration_server::ConfigurationServer;
    use crate::service::module::Clock;
    use crate::service::module::module::Module;
    use crate::service::registrar::registrar::Registrar;
    use crate::service::transport_service::TransportIndication;
    use crate::service::transport_service::TransportRequest;
    use crate::function::test::RemoteAmsPools;
    use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
    use crate::function::test::TestRemoteAmsManagementInformationBase;
    use crate::function::remote_ams_gateway_state::KnownNeighbor;
    use crate::function::remote_ams_gateway_state::NetworkConfiguration;
    use crate::service::remote_ams_gateway::remote_ams_gateway::RemoteAmsGateway;

    pub(crate) const TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM: usize = 128;
    pub(crate) const META_AMS_PROTOCOL_DATA_UNIT_LENGTH_MAXIMUM: usize = 256;
    pub(crate) const OUTBOX_LENGTH: usize = 1024;
    pub(crate) const TIME_CODE_PREAMBLE_FIELD: [u8; 1] = [0b0001_1101];
    pub(crate) const CONFIGURATION_SERVER_ADDRESS: u32 = 10;
    pub(crate) const REGISTRAR_ADDRESS: u32 = 20;
    pub(crate) const REGISTRAR_ENDPOINT_NAME: &[u8] = b"host:20";

    pub(crate) fn meta_ams_configuration(checksum_flag: bool) -> MetaAmsConfiguration<'static> {
        MetaAmsConfiguration {
            checksum_flag,
            time_code_preamble_field: &TIME_CODE_PREAMBLE_FIELD,
        }
    }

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

    pub(crate) struct QueuedMessage {
        pub(crate) destination: u32,
        pub(crate) source: u32,
        pub(crate) meta_ams_protocol_data_unit: [u8; META_AMS_PROTOCOL_DATA_UNIT_LENGTH_MAXIMUM],
        pub(crate) length: usize,
    }

    impl QueuedMessage {
        pub(crate) fn meta_ams_protocol_data_unit_type(&self) -> MetaAmsProtocolDataUnitType {
            receive_meta_ams_protocol_data_unit(&TestManagementInformationBase, &self.meta_ams_protocol_data_unit[..self.length]).unwrap().meta_ams_header.meta_ams_protocol_data_unit_type
        }
    }

    pub(crate) struct QueueLowerLayer {
        pub(crate) source: u32,
        pub(crate) messages: [Option<QueuedMessage>; 16],
        pub(crate) failing: bool,
    }

    impl QueueLowerLayer {
        pub(crate) fn new(source: u32) -> Self {
            Self {
                source,
                messages: [const { None }; 16],
                failing: false,
            }
        }

        pub(crate) fn count(&self) -> usize {
            self.messages.iter().flatten().count()
        }

        pub(crate) fn message(&self, index: usize) -> &QueuedMessage {
            self.messages.iter().flatten().nth(index).unwrap()
        }
    }

    impl<'p> Sender<TransportRequest<'p, u32>> for QueueLowerLayer {
        type Error = ();

        async fn send(&mut self, transport_request: &TransportRequest<'p, u32>) -> Result<(), Self::Error> {
            if self.failing {
                return Err(());
            }

            let length = transport_request.transport_service_data_unit.len();
            let mut meta_ams_protocol_data_unit = [0u8; META_AMS_PROTOCOL_DATA_UNIT_LENGTH_MAXIMUM];

            meta_ams_protocol_data_unit[..length].copy_from_slice(transport_request.transport_service_data_unit);

            let entry = self.messages.iter_mut().find(|entry| entry.is_none()).unwrap();

            *entry = Some(QueuedMessage {
                destination: transport_request.destination_transport_service_address,
                source: self.source,
                meta_ams_protocol_data_unit,
                length,
            });

            Ok(())
        }
    }

    #[derive(Default)]
    pub(crate) struct RecordingMetaAmsUser {
        pub(crate) indications: [Option<MetaAmsIndication>; 8],
        pub(crate) count: usize,
    }

    impl Sender<MetaAmsIndication> for RecordingMetaAmsUser {
        type Error = ();

        async fn send(&mut self, meta_ams_indication: &MetaAmsIndication) -> Result<(), Self::Error> {
            self.indications[self.count] = Some(*meta_ams_indication);
            self.count += 1;

            Ok(())
        }
    }

    #[derive(Default)]
    pub(crate) struct RecordingUser {
        pub(crate) register_count: usize,
        pub(crate) unregister_count: usize,
        pub(crate) assert_subscription_count: usize,
        pub(crate) cancel_subscription_count: usize,
        pub(crate) assert_invitation_count: usize,
        pub(crate) cancel_invitation_count: usize,
        pub(crate) module_is_dead_count: usize,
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

    impl Sender<RegisterIndication> for RecordingUser {
        type Error = ();

        async fn send(&mut self, _register_indication: &RegisterIndication) -> Result<(), Self::Error> {
            self.register_count += 1;

            Ok(())
        }
    }

    impl Sender<UnregisterIndication> for RecordingUser {
        type Error = ();

        async fn send(&mut self, _unregister_indication: &UnregisterIndication) -> Result<(), Self::Error> {
            self.unregister_count += 1;

            Ok(())
        }
    }

    impl Sender<AssertSubscriptionIndication> for RecordingUser {
        type Error = ();

        async fn send(&mut self, _assert_subscription_indication: &AssertSubscriptionIndication) -> Result<(), Self::Error> {
            self.assert_subscription_count += 1;

            Ok(())
        }
    }

    impl Sender<CancelSubscriptionIndication> for RecordingUser {
        type Error = ();

        async fn send(&mut self, _cancel_subscription_indication: &CancelSubscriptionIndication) -> Result<(), Self::Error> {
            self.cancel_subscription_count += 1;

            Ok(())
        }
    }

    impl Sender<AssertInvitationIndication> for RecordingUser {
        type Error = ();

        async fn send(&mut self, _assert_invitation_indication: &AssertInvitationIndication) -> Result<(), Self::Error> {
            self.assert_invitation_count += 1;

            Ok(())
        }
    }

    impl Sender<CancelInvitationIndication> for RecordingUser {
        type Error = ();

        async fn send(&mut self, _cancel_invitation_indication: &CancelInvitationIndication) -> Result<(), Self::Error> {
            self.cancel_invitation_count += 1;

            Ok(())
        }
    }

    impl Sender<ModuleIsDeadIndication> for RecordingUser {
        type Error = ();

        async fn send(&mut self, _module_is_dead_indication: &ModuleIsDeadIndication) -> Result<(), Self::Error> {
            self.module_is_dead_count += 1;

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
        pub(crate) contact_summary: [u8; 128],
        pub(crate) outbox_buffer: [u8; OUTBOX_LENGTH],
        pub(crate) transmissions: [Option<Transmission<u32>>; 8],
        pub(crate) indications: [Option<MetaAmsIndication>; 16],
    }

    pub(crate) type TestModule<'s> = Module<'s, TestManagementInformationBase, TestClock, u32, RecordingLowerLayer, QueueLowerLayer, RecordingUser>;
    pub(crate) type TestRegistrar<'s> = Registrar<'s, TestManagementInformationBase, TestClock, u32, QueueLowerLayer, RecordingMetaAmsUser>;
    pub(crate) type TestConfigurationServer<'s> = ConfigurationServer<'s, TestManagementInformationBase, TestClock, u32, QueueLowerLayer, RecordingMetaAmsUser>;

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
                contact_summary: [0u8; 128],
                outbox_buffer: [0u8; OUTBOX_LENGTH],
                transmissions: [const { None }; 8],
                indications: [None; 16],
            }
        }

        pub(crate) fn module(&mut self, module_number: u8, checksum_flag: bool) -> TestModule<'_> {
            let module_state = ModuleState::new(0, module_number, 3, &mut self.noted_modules, &mut self.noted_subscriptions, &mut self.noted_invitations, &mut self.pending_queries);
            let meta_ams_module_state = MetaAmsModuleState::new(&mut self.contact_summary);
            let outbox = Outbox::new(&mut self.outbox_buffer, &mut self.transmissions, &mut self.indications);
            let meta_ams_address = 20 + u32::from(module_number);

            Module::new(TestManagementInformationBase, TestClock { now: Duration::ZERO }, module_state, meta_ams_module_state, meta_ams_configuration(checksum_flag), RecordingLowerLayer::new(), QueueLowerLayer::new(meta_ams_address), RecordingUser::default(), outbox, &mut self.transmission_buffer, &mut self.envelope_buffer, &mut self.reception_buffer)
        }
    }

    pub(crate) struct RegistrarPools {
        pub(crate) registered_modules: [Option<RegisteredModule<u32>>; 4],
        pub(crate) noted_registrars: [Option<NotedRegistrar<u32>>; 2],
        pub(crate) outbox_buffer: [u8; OUTBOX_LENGTH],
        pub(crate) transmissions: [Option<Transmission<u32>>; 8],
        pub(crate) indications: [Option<MetaAmsIndication>; 8],
    }

    impl RegistrarPools {
        pub(crate) fn new() -> Self {
            Self {
                registered_modules: [const { None }; 4],
                noted_registrars: [const { None }; 2],
                outbox_buffer: [0u8; OUTBOX_LENGTH],
                transmissions: [const { None }; 8],
                indications: [None; 8],
            }
        }

        pub(crate) fn registrar(&mut self, unit_number: u16) -> TestRegistrar<'_> {
            let registrar_state = RegistrarState::new(VENTURE_NUMBER, unit_number, REGISTRAR_ENDPOINT_NAME, &mut self.registered_modules, &mut self.noted_registrars, Duration::ZERO);
            let outbox = Outbox::new(&mut self.outbox_buffer, &mut self.transmissions, &mut self.indications);

            Registrar::new(TestManagementInformationBase, TestClock { now: Duration::ZERO }, registrar_state, meta_ams_configuration(true), outbox, QueueLowerLayer::new(REGISTRAR_ADDRESS), RecordingMetaAmsUser::default())
        }
    }

    pub(crate) struct ConfigurationServerPools {
        pub(crate) noted_registrars: [Option<NotedCellRegistrar<u32>>; 2],
        pub(crate) outbox_buffer: [u8; OUTBOX_LENGTH],
        pub(crate) transmissions: [Option<Transmission<u32>>; 8],
        pub(crate) indications: [Option<MetaAmsIndication>; 8],
    }

    impl ConfigurationServerPools {
        pub(crate) fn new() -> Self {
            Self {
                noted_registrars: [const { None }; 2],
                outbox_buffer: [0u8; OUTBOX_LENGTH],
                transmissions: [const { None }; 8],
                indications: [None; 8],
            }
        }

        pub(crate) fn configuration_server(&mut self) -> TestConfigurationServer<'_> {
            let configuration_server_state = ConfigurationServerState::new(0, &mut self.noted_registrars, Duration::ZERO);
            let outbox = Outbox::new(&mut self.outbox_buffer, &mut self.transmissions, &mut self.indications);

            ConfigurationServer::new(TestManagementInformationBase, TestClock { now: Duration::ZERO }, configuration_server_state, meta_ams_configuration(true), outbox, QueueLowerLayer::new(CONFIGURATION_SERVER_ADDRESS), RecordingMetaAmsUser::default())
        }
    }

    pub(crate) struct RecordingLocalModule {
        pub(crate) assert_subscription_requests: [Option<AssertSubscriptionRequest>; 8],
        pub(crate) assert_subscription_count: usize,
        pub(crate) cancel_subscription_requests: [Option<CancelSubscriptionRequest>; 8],
        pub(crate) cancel_subscription_count: usize,
        pub(crate) send_count: usize,
        pub(crate) last_send: Option<(u16, u16, u8, i16)>,
        pub(crate) last_application_data: [u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM],
        pub(crate) last_application_data_length: usize,
        pub(crate) failing: bool,
    }

    impl Default for RecordingLocalModule {
        fn default() -> Self {
            Self {
                assert_subscription_requests: [None; 8],
                assert_subscription_count: 0,
                cancel_subscription_requests: [None; 8],
                cancel_subscription_count: 0,
                send_count: 0,
                last_send: None,
                last_application_data: [0u8; TRANSPORT_SERVICE_DATA_UNIT_LENGTH_MAXIMUM],
                last_application_data_length: 0,
                failing: false,
            }
        }
    }

    impl RecordingLocalModule {
        pub(crate) fn last_application_data(&self) -> &[u8] {
            &self.last_application_data[..self.last_application_data_length]
        }
    }

    impl Sender<AssertSubscriptionRequest> for RecordingLocalModule {
        type Error = ();

        async fn send(&mut self, assert_subscription_request: &AssertSubscriptionRequest) -> Result<(), Self::Error> {
            if self.failing {
                return Err(());
            }

            self.assert_subscription_requests[self.assert_subscription_count] = Some(*assert_subscription_request);
            self.assert_subscription_count += 1;

            Ok(())
        }
    }

    impl Sender<CancelSubscriptionRequest> for RecordingLocalModule {
        type Error = ();

        async fn send(&mut self, cancel_subscription_request: &CancelSubscriptionRequest) -> Result<(), Self::Error> {
            if self.failing {
                return Err(());
            }

            self.cancel_subscription_requests[self.cancel_subscription_count] = Some(*cancel_subscription_request);
            self.cancel_subscription_count += 1;

            Ok(())
        }
    }

    impl<'p> Sender<SendRequest<'p>> for RecordingLocalModule {
        type Error = ();

        async fn send(&mut self, send_request: &SendRequest<'p>) -> Result<(), Self::Error> {
            if self.failing {
                return Err(());
            }

            let application_data = send_request.application_data.unwrap();

            self.last_send = Some((send_request.continuum_number_of_destination, send_request.unit_number_of_destination, send_request.module_number_of_destination, send_request.subject_number));
            self.last_application_data[..application_data.len()].copy_from_slice(application_data);
            self.last_application_data_length = application_data.len();
            self.send_count += 1;

            Ok(())
        }
    }

    pub(crate) type TestRemoteAmsGateway<'s> = RemoteAmsGateway<'s, TestRemoteAmsManagementInformationBase, RecordingLocalModule, QueueLowerLayer>;

    pub(crate) fn remote_ams_gateway(remote_ams_pools: &mut RemoteAmsPools, management_information_base: TestRemoteAmsManagementInformationBase, address: u32) -> TestRemoteAmsGateway<'_> {
        let (remote_ams_gateway_state, outbox) = remote_ams_pools.parts();

        RemoteAmsGateway::new(management_information_base, remote_ams_gateway_state, BEST_EFFORT, false, outbox, RecordingLocalModule::default(), QueueLowerLayer::new(address))
    }

    pub(crate) fn deliver_between_gateways<'s>(first_gateway: &mut TestRemoteAmsGateway<'s>, second_gateway: &mut TestRemoteAmsGateway<'s>) -> usize {
        let mut delivered = 0;

        loop {
            let message = match first_gateway.channel.messages.iter_mut().find_map(|entry| entry.take()) {
                Some(message) => Some((message, true)),
                None => second_gateway.channel.messages.iter_mut().find_map(|entry| entry.take()).map(|message| (message, false)),
            };

            let (message, from_first_gateway) = match message {
                Some(message) => message,
                None => return delivered,
            };

            let transport_indication = TransportIndication::new(&message.meta_ams_protocol_data_unit[..message.length], message.source, 0);
            let destination_gateway = if from_first_gateway { &mut *second_gateway } else { &mut *first_gateway };

            assert_eq!(block_on(destination_gateway.channel_indication(&transport_indication)), Ok(()));

            delivered += 1;
        }
    }

    pub(crate) struct Network<'n, 's> {
        pub(crate) configuration_server: &'n mut TestConfigurationServer<'s>,
        pub(crate) registrar: &'n mut TestRegistrar<'s>,
        pub(crate) modules: [&'n mut TestModule<'s>; 2],
    }

    impl Network<'_, '_> {
        pub(crate) fn set_time(&mut self, now: Duration) {
            self.configuration_server.clock.now = now;
            self.registrar.clock.now = now;

            for module in self.modules.iter_mut() {
                module.clock.now = now;
            }
        }

        pub(crate) fn poll(&mut self) {
            assert_eq!(block_on(self.configuration_server.poll()), Ok(()));
            assert_eq!(block_on(self.registrar.poll()), Ok(()));

            for module in self.modules.iter_mut() {
                assert_eq!(block_on(module.poll()), Ok(()));
            }
        }

        fn take(&mut self) -> Option<QueuedMessage> {
            let [first_module, second_module] = &mut self.modules;
            let lower_layers = [&mut self.configuration_server.lower_layer, &mut self.registrar.lower_layer, &mut first_module.meta_ams_lower_layer, &mut second_module.meta_ams_lower_layer];

            for lower_layer in lower_layers {
                if let Some(index) = lower_layer.messages.iter().position(|entry| entry.is_some()) {
                    let message = lower_layer.messages[index].take();

                    lower_layer.messages[index..].rotate_left(1);

                    return message;
                }
            }

            None
        }

        pub(crate) fn deliver(&mut self) -> usize {
            let mut delivered = 0;

            while let Some(message) = self.take() {
                let transport_indication = TransportIndication::new(&message.meta_ams_protocol_data_unit[..message.length], message.source, 0);

                match message.destination {
                    CONFIGURATION_SERVER_ADDRESS => assert_eq!(block_on(self.configuration_server.transport_indication(&transport_indication)), Ok(())),
                    REGISTRAR_ADDRESS => assert_eq!(block_on(self.registrar.transport_indication(&transport_indication)), Ok(())),
                    21 => assert_eq!(block_on(self.modules[0].meta_ams_transport_indication(&transport_indication)), Ok(())),
                    22 => assert_eq!(block_on(self.modules[1].meta_ams_transport_indication(&transport_indication)), Ok(())),
                    _ => {},
                }

                delivered += 1;
            }

            delivered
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

    #[test]
    fn registers_modules_and_exchanges_meta_ams_messages() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut registrar_pools = RegistrarPools::new();
        let mut first_pools = Pools::new();
        let mut second_pools = Pools::new();
        let mut configuration_server = configuration_server_pools.configuration_server();
        let mut registrar = registrar_pools.registrar(0);
        let mut first_module = first_pools.module(1, true);
        let mut second_module = second_pools.module(2, true);
        let mut network = Network {
            configuration_server: &mut configuration_server,
            registrar: &mut registrar,
            modules: [&mut first_module, &mut second_module],
        };

        network.poll();
        network.deliver();

        assert_eq!(network.registrar.registrar_state.status, RegistrarStatus::Running);
        assert_eq!(network.registrar.registrar_state.configuration_server_address, Some(CONFIGURATION_SERVER_ADDRESS));
        assert_eq!(network.configuration_server.configuration_server_state.noted_registrar_index(VENTURE_NUMBER, 0), Some(0));

        network.set_time(Duration::from_secs(61));

        let first_delivery_specification = [DeliveryPointSpecification { transport_service_name: b"udp", transport_service_endpoint_specification: b"@:31" }];
        let second_delivery_specification = [DeliveryPointSpecification { transport_service_name: b"udp", transport_service_endpoint_specification: b"@:32" }];
        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, Some(b"@:21"), Some(&first_delivery_specification)).unwrap();

        assert_eq!(block_on(network.modules[0].send(&register_request)), Ok(()));

        network.deliver();

        assert_eq!(network.modules[0].meta_ams_module_state.registration_state, RegistrationState::Registered);
        assert_eq!(network.modules[0].module_state.module_number, 1);
        assert_eq!(network.modules[0].meta_ams_module_state.registrar_address, Some(REGISTRAR_ADDRESS));
        assert_eq!(network.modules[0].user.assert_invitation_count, 1);

        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, Some(b"@:22"), Some(&second_delivery_specification)).unwrap();

        assert_eq!(block_on(network.modules[1].send(&register_request)), Ok(()));

        network.deliver();

        assert_eq!(network.modules[1].meta_ams_module_state.registration_state, RegistrationState::Registered);
        assert_eq!(network.modules[1].module_state.module_number, 2);
        assert_eq!(network.modules[0].user.register_count, 1);
        assert_eq!(network.modules[1].user.register_count, 1);
        assert_eq!(network.modules[0].user.assert_invitation_count, 2);
        assert_eq!(network.modules[1].user.assert_invitation_count, 2);
        assert_eq!(network.modules[0].module_state.noted_module_index(0, 2), Some(0));
        assert_eq!(network.modules[1].module_state.noted_module_index(0, 1), Some(0));

        let assert_subscription_request = AssertSubscriptionRequest::new(5, BEST_EFFORT, None, None, LOCAL_CONTINUUM_NUMBER, 0, 0).unwrap();

        assert_eq!(block_on(network.modules[1].send(&assert_subscription_request)), Ok(()));

        network.deliver();

        assert_eq!(network.modules[0].user.assert_subscription_count, 1);
        assert_eq!(network.modules[1].user.assert_subscription_count, 1);

        let publish_request = PublishRequest::new(5, None, None, 1, Some(&[4]), None).unwrap();

        assert_eq!(block_on(network.modules[0].send(&publish_request)), Ok(()));
        assert_eq!(network.modules[0].lower_layer.count, 1);
        assert_eq!(network.modules[0].lower_layer.addresses[0], 32);

        let [first_module, second_module] = &mut network.modules;
        let transport_indication = TransportIndication::new(first_module.lower_layer.transport_service_data_unit(0), 31u32, 0);

        assert_eq!(block_on(second_module.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(network.modules[1].user.message_count, 1);
        assert_eq!(network.modules[1].user.source_module_number, 1);

        let cancel_subscription_request = CancelSubscriptionRequest::new(5, LOCAL_CONTINUUM_NUMBER, 0, 0).unwrap();

        assert_eq!(block_on(network.modules[1].send(&cancel_subscription_request)), Ok(()));

        network.deliver();

        assert_eq!(network.modules[0].user.cancel_subscription_count, 1);
        assert_eq!(block_on(network.modules[1].send(&cancel_subscription_request)), Ok(()));
        assert_eq!(network.modules[1].user.faults[0], Some(FaultExpression::RedundantCancellation));

        network.set_time(Duration::from_secs(81));
        network.poll();

        assert!(network.deliver() > 0);
        assert_eq!(network.modules[0].module_state.noted_module_index(0, 2), Some(0));
        assert_eq!(network.modules[0].user.fault_count, 0);

        assert_eq!(block_on(network.modules[1].send(&UnregisterRequest::new(2))), Ok(()));
        assert_eq!(network.modules[1].meta_ams_module_state.registration_state, RegistrationState::Stopped);

        network.deliver();

        assert_eq!(network.modules[0].user.unregister_count, 1);
        assert_eq!(network.modules[0].user.cancel_invitation_count, 1);
        assert_eq!(network.modules[0].module_state.noted_module_index(0, 2), None);
        assert_eq!(network.registrar.registrar_state.registered_module_index(2), None);
        assert_eq!(network.registrar.registrar_state.registered_module_index(1), Some(0));
    }

    #[test]
    fn relays_messages_between_continua_through_remote_ams_gateways() {
        const FIRST_GATEWAY_NEIGHBORS: [KnownNeighbor<u32>; 1] = [KnownNeighbor { neighbor: 2, continuum_number: 2 }];
        const SECOND_GATEWAY_NEIGHBORS: [KnownNeighbor<u32>; 1] = [KnownNeighbor { neighbor: 1, continuum_number: 1 }];

        let mut first_pools = RemoteAmsPools::new();
        let mut second_pools = RemoteAmsPools::new();
        let mut first_gateway = remote_ams_gateway(&mut first_pools, TestRemoteAmsManagementInformationBase { local_continuum_number: 1, network_configuration: NetworkConfiguration::Mesh, known_neighbors: &FIRST_GATEWAY_NEIGHBORS }, 1);
        let mut second_gateway = remote_ams_gateway(&mut second_pools, TestRemoteAmsManagementInformationBase { local_continuum_number: 2, network_configuration: NetworkConfiguration::Mesh, known_neighbors: &SECOND_GATEWAY_NEIGHBORS }, 2);

        assert_eq!(block_on(first_gateway.declare()), Ok(()));
        assert_eq!(block_on(second_gateway.declare()), Ok(()));
        assert_eq!(deliver_between_gateways(&mut first_gateway, &mut second_gateway), 2);
        assert_eq!(first_gateway.local_module.assert_subscription_count, 2);
        assert_eq!(first_gateway.local_module.assert_subscription_requests[1].unwrap().subject_number, -2);
        assert_eq!(first_gateway.remote_ams_gateway_state.conduit(2), Some(0));
        assert_eq!(second_gateway.remote_ams_gateway_state.conduit(1), Some(0));

        let assert_subscription_indication = AssertSubscriptionIndication::new(2, 0, 5, BEST_EFFORT, 8, 0, 0, 0, 0).unwrap();

        assert_eq!(block_on(second_gateway.send(&assert_subscription_indication)), Ok(()));
        assert_eq!(deliver_between_gateways(&mut first_gateway, &mut second_gateway), 1);
        assert_eq!(first_gateway.local_module.assert_subscription_count, 3);
        assert_eq!(first_gateway.local_module.assert_subscription_requests[2].unwrap().subject_number, 5);

        let application_data = [0xAB, 0xCD];
        let message_indication = MessageIndication::new(1, 0, 3, 5, 8, 0, 2, Some(&application_data), None).unwrap();

        assert_eq!(block_on(first_gateway.send(&RegisterIndication::new(3, 0, 3))), Ok(()));
        assert_eq!(block_on(first_gateway.send(&message_indication)), Ok(()));
        assert_eq!(deliver_between_gateways(&mut first_gateway, &mut second_gateway), 1);
        assert_eq!(second_gateway.local_module.last_send, Some((2, 0, 2, -2)));

        let application_ams_message = ApplicationAmsMessage::new(second_gateway.local_module.last_application_data()).unwrap();

        assert_eq!(application_ams_message.application_ams_message_header().source_continuum_number(), 1);
        assert_eq!(application_ams_message.application_ams_message_header().source_module_number(), 3);
        assert_eq!(application_ams_message.application_data(), Ok(&application_data[..]));

        let cancel_subscription_indication = CancelSubscriptionIndication::new(2, 0, 5, 0, 0, 0).unwrap();

        assert_eq!(block_on(second_gateway.send(&cancel_subscription_indication)), Ok(()));
        assert_eq!(deliver_between_gateways(&mut first_gateway, &mut second_gateway), 1);
        assert_eq!(first_gateway.local_module.cancel_subscription_count, 1);
        assert_eq!(first_gateway.local_module.cancel_subscription_requests[0].unwrap().subject_number, 5);
    }
}
