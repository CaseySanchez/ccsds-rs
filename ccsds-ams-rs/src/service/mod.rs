pub mod asynchronous_message_service;
pub mod configuration_server;
pub mod module;
pub mod registrar;
pub mod remote_ams_gateway;
pub mod transport_service;

#[cfg(test)]
pub(crate) mod test {
    #[cfg(feature = "async")]
    use core::future::pending;
    #[cfg(feature = "async")]
    use core::future::ready;
    use core::time::Duration;

    #[cfg(feature = "async")]
    use ccsds_io_rs::alarm::Alarm;
    #[cfg(feature = "async")]
    use ccsds_io_rs::deliver::Deliver;
    #[cfg(feature = "async")]
    use ccsds_io_rs::error_type::ErrorType;
    #[cfg(feature = "async")]
    use ccsds_io_rs::receive::Receive;

    use crate::function::MetaAmsConfiguration;
    use crate::function::MetaAmsIndication;
    use crate::function::Outbox;
    use crate::function::Transmission;
    use crate::function::configuration_server_state::NotedCellRegistrar;
    use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
    use crate::function::meta_ams_module_state::RegistrationState;
    use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
    use crate::function::module_state::NotedAssertion;
    use crate::function::module_state::NotedModule;
    use crate::function::module_state::PendingQuery;
    use crate::function::module_state::module_state::ModuleState;
    use crate::function::receive_meta_ams_protocol_data_unit;
    use crate::function::registrar_state::NotedRegistrar;
    use crate::function::registrar_state::RegisteredModule;
    use crate::function::registrar_state::RegistrarStatus;
    use crate::function::registrar_state::registrar_state::RegistrarState;
    use crate::function::remote_ams_gateway_state::KnownNeighbor;
    use crate::function::remote_ams_gateway_state::NetworkConfiguration;
    use crate::function::test::BEST_EFFORT;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRemoteAmsManagementInformationBase;
    use crate::function::test::VENTURE_NUMBER;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::service::asynchronous_message_service::DeliveryPointSpecification;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::Indication;
    use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;
    use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
    use crate::service::asynchronous_message_service::cancel_subscription_indication::CancelSubscriptionIndication;
    use crate::service::asynchronous_message_service::cancel_subscription_request::CancelSubscriptionRequest;
    use crate::service::asynchronous_message_service::message_indication::MessageIndication;
    use crate::service::asynchronous_message_service::publish_request::PublishRequest;
    use crate::service::asynchronous_message_service::query_request::QueryRequest;
    use crate::service::asynchronous_message_service::register_indication::RegisterIndication;
    use crate::service::asynchronous_message_service::register_request::RegisterRequest;
    use crate::service::asynchronous_message_service::reply_request::ReplyRequest;
    use crate::service::asynchronous_message_service::send_request::SendRequest;
    use crate::service::asynchronous_message_service::unregister_request::UnregisterRequest;
    use crate::service::configuration_server::ConfigurationServerError;
    use crate::service::configuration_server::configuration_server::ConfigurationServer;
    use crate::service::configuration_server::configuration_server::ConfigurationServerOutput;
    use crate::service::configuration_server::configuration_server::ConfigurationServerOutputs;
    use crate::service::module::Clock;
    use crate::service::module::ModuleError;
    #[cfg(feature = "async")]
    use crate::service::module::ModuleInput;
    use crate::service::module::module::Module;
    use crate::service::module::module::ModuleOutput;
    use crate::service::module::module::ModuleOutputs;
    use crate::service::registrar::RegistrarError;
    use crate::service::registrar::registrar::Registrar;
    use crate::service::registrar::registrar::RegistrarOutput;
    use crate::service::registrar::registrar::RegistrarOutputs;
    use crate::service::remote_ams_gateway::RemoteAmsGatewayError;
    #[cfg(feature = "async")]
    use crate::service::remote_ams_gateway::RemoteAmsGatewayInput;
    use crate::service::remote_ams_gateway::remote_ams_gateway::RemoteAmsGateway;
    use crate::service::remote_ams_gateway::remote_ams_gateway::RemoteAmsGatewayOutput;
    use crate::service::remote_ams_gateway::remote_ams_gateway::RemoteAmsGatewayOutputs;
    use crate::service::transport_service::transport_indication::TransportIndication;
    use crate::service::transport_service::transport_request::TransportRequest;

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

    pub(crate) struct TestClock {
        pub(crate) now: Duration,
    }

    impl Clock for TestClock {
        fn now(&self) -> Duration {
            self.now
        }
    }

    #[cfg(feature = "async")]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum TestIoError {
        Rejected,
        Exhausted,
    }

    #[cfg(feature = "async")]
    impl Alarm for TestClock {
        type Instant = Duration;

        fn wait_until(&mut self, instant: Duration) -> impl Future<Output = ()> {
            self.now = self.now.max(instant);

            ready(())
        }
    }

    #[cfg(feature = "async")]
    pub(crate) struct TestTransport {
        pub(crate) sent: QueueLowerLayer,
        pub(crate) received: [Option<QueuedMessage>; 4],
        pub(crate) receive_failing: bool,
        pub(crate) pending_when_empty: bool,
    }

    #[cfg(feature = "async")]
    impl TestTransport {
        pub(crate) fn new(source: u32) -> Self {
            Self {
                sent: QueueLowerLayer::new(source),
                received: [const { None }; 4],
                receive_failing: false,
                pending_when_empty: true,
            }
        }

        pub(crate) fn push(&mut self, transport_service_data_unit: &[u8], source: u32) {
            let length = transport_service_data_unit.len();
            let mut meta_ams_protocol_data_unit = [0u8; META_AMS_PROTOCOL_DATA_UNIT_LENGTH_MAXIMUM];

            meta_ams_protocol_data_unit[..length].copy_from_slice(transport_service_data_unit);

            let entry = self.received.iter_mut().find(|entry| entry.is_none()).unwrap();

            *entry = Some(QueuedMessage {
                destination: 0,
                source,
                meta_ams_protocol_data_unit,
                length,
            });
        }
    }

    #[cfg(feature = "async")]
    impl ErrorType for TestTransport {
        type Error = TestIoError;
    }

    #[cfg(feature = "async")]
    impl<'a> Deliver<TransportRequest<'a, u32>> for TestTransport {
        fn deliver(&mut self, transport_request: TransportRequest<'a, u32>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.sent.record(&transport_request) {
                ready(Ok(()))
            } else {
                ready(Err(TestIoError::Rejected))
            }
        }
    }

    #[cfg(feature = "async")]
    impl Receive for TestTransport {
        type Item<'b> = TransportIndication<'b, u32>;

        async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<TransportIndication<'b, u32>, TestIoError> {
            if self.receive_failing {
                return Err(TestIoError::Rejected);
            }

            match self.received.iter_mut().find_map(|entry| entry.take()) {
                Some(message) => {
                    buffer[..message.length].copy_from_slice(&message.meta_ams_protocol_data_unit[..message.length]);

                    let buffer: &'b [u8] = buffer;

                    Ok(TransportIndication::new(&buffer[..message.length], message.source, 0))
                },
                None if self.pending_when_empty => pending().await,
                None => Err(TestIoError::Exhausted),
            }
        }
    }

    #[cfg(feature = "async")]
    impl ErrorType for RecordingUser {
        type Error = TestIoError;
    }

    #[cfg(feature = "async")]
    impl<'a> Deliver<Indication<'a>> for RecordingUser {
        fn deliver(&mut self, indication: Indication<'a>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.record(indication);

            ready(Ok(()))
        }
    }

    #[cfg(feature = "async")]
    impl<ManagementInformationBaseError> Deliver<ModuleError<ManagementInformationBaseError>> for RecordingUser {
        fn deliver(&mut self, _module_error: ModuleError<ManagementInformationBaseError>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing || self.provider_errors == PROVIDER_ERRORS_CAPACITY {
                return ready(Err(TestIoError::Rejected));
            }

            self.provider_errors += 1;

            ready(Ok(()))
        }
    }

    #[cfg(feature = "async")]
    impl ErrorType for RecordingMetaAmsUser {
        type Error = TestIoError;
    }

    #[cfg(feature = "async")]
    impl Deliver<MetaAmsIndication> for RecordingMetaAmsUser {
        fn deliver(&mut self, meta_ams_indication: MetaAmsIndication) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.record(meta_ams_indication);

            ready(Ok(()))
        }
    }

    #[cfg(feature = "async")]
    impl<ManagementInformationBaseError> Deliver<RegistrarError<ManagementInformationBaseError>> for RecordingMetaAmsUser {
        fn deliver(&mut self, _registrar_error: RegistrarError<ManagementInformationBaseError>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing || self.provider_errors == PROVIDER_ERRORS_CAPACITY {
                return ready(Err(TestIoError::Rejected));
            }

            self.provider_errors += 1;

            ready(Ok(()))
        }
    }

    #[cfg(feature = "async")]
    impl<ManagementInformationBaseError> Deliver<ConfigurationServerError<ManagementInformationBaseError>> for RecordingMetaAmsUser {
        fn deliver(&mut self, _configuration_server_error: ConfigurationServerError<ManagementInformationBaseError>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing || self.provider_errors == PROVIDER_ERRORS_CAPACITY {
                return ready(Err(TestIoError::Rejected));
            }

            self.provider_errors += 1;

            ready(Ok(()))
        }
    }

    #[cfg(feature = "async")]
    impl ErrorType for RecordingLocalModule {
        type Error = TestIoError;
    }

    #[cfg(feature = "async")]
    impl Deliver<AssertSubscriptionRequest> for RecordingLocalModule {
        fn deliver(&mut self, assert_subscription_request: AssertSubscriptionRequest) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.record_assert_subscription_request(assert_subscription_request);

            ready(Ok(()))
        }
    }

    #[cfg(feature = "async")]
    impl Deliver<CancelSubscriptionRequest> for RecordingLocalModule {
        fn deliver(&mut self, cancel_subscription_request: CancelSubscriptionRequest) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.record_cancel_subscription_request(cancel_subscription_request);

            ready(Ok(()))
        }
    }

    #[cfg(feature = "async")]
    impl<'a> Deliver<SendRequest<&'a [u8]>> for RecordingLocalModule {
        fn deliver(&mut self, send_request: SendRequest<&'a [u8]>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.record_send_request(send_request);

            ready(Ok(()))
        }
    }

    #[cfg(feature = "async")]
    impl<ManagementInformationBaseError> Deliver<RemoteAmsGatewayError<ManagementInformationBaseError>> for RecordingLocalModule {
        fn deliver(&mut self, _remote_ams_gateway_error: RemoteAmsGatewayError<ManagementInformationBaseError>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.provider_errors += 1;

            ready(Ok(()))
        }
    }

    #[cfg(feature = "async")]
    pub(crate) struct TestInputs<Input> {
        pub(crate) inputs: [Option<Input>; 2],
        pub(crate) pending_when_empty: bool,
    }

    #[cfg(feature = "async")]
    impl<Input> TestInputs<Input> {
        pub(crate) fn new(input: Option<Input>, pending_when_empty: bool) -> Self {
            Self {
                inputs: [input, None],
                pending_when_empty,
            }
        }

        async fn next(&mut self) -> Result<Input, TestIoError> {
            match self.inputs.iter_mut().find_map(|entry| entry.take()) {
                Some(input) => Ok(input),
                None if self.pending_when_empty => pending().await,
                None => Err(TestIoError::Exhausted),
            }
        }
    }

    #[cfg(feature = "async")]
    impl<Input> ErrorType for TestInputs<Input> {
        type Error = TestIoError;
    }

    #[cfg(feature = "async")]
    impl Receive for TestInputs<ModuleInput<'static, &'static [u8]>> {
        type Item<'b> = ModuleInput<'b, &'b [u8]>;

        async fn receive<'b>(&mut self, _buffer: &'b mut [u8]) -> Result<ModuleInput<'b, &'b [u8]>, TestIoError> {
            self.next().await
        }
    }

    #[cfg(feature = "async")]
    impl Receive for TestInputs<RemoteAmsGatewayInput<u32, &'static [u8]>> {
        type Item<'b> = RemoteAmsGatewayInput<u32, &'b [u8]>;

        async fn receive<'b>(&mut self, _buffer: &'b mut [u8]) -> Result<RemoteAmsGatewayInput<u32, &'b [u8]>, TestIoError> {
            self.next().await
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

    impl RecordingLowerLayer {
        pub(crate) fn record(&mut self, transport_request: &TransportRequest<'_, u32>) -> bool {
            if self.failing {
                return false;
            }

            let length = transport_request.transport_service_data_unit.len();

            self.transport_service_data_units[self.count][..length].copy_from_slice(transport_request.transport_service_data_unit);
            self.lengths[self.count] = length;
            self.addresses[self.count] = transport_request.destination_transport_service_address;
            self.flow_labels[self.count] = transport_request.flow_label;
            self.count += 1;

            true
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

    impl QueueLowerLayer {
        pub(crate) fn record(&mut self, transport_request: &TransportRequest<'_, u32>) -> bool {
            if self.failing {
                return false;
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

            true
        }
    }

    /// The errors of a provider that a recording user accepts before it rejects them.
    #[cfg(feature = "async")]
    pub(crate) const PROVIDER_ERRORS_CAPACITY: usize = 10;

    #[derive(Default)]
    pub(crate) struct RecordingMetaAmsUser {
        pub(crate) indications: [Option<MetaAmsIndication>; 8],
        pub(crate) count: usize,
        #[cfg(feature = "async")]
        pub(crate) failing: bool,
        #[cfg(feature = "async")]
        pub(crate) provider_errors: usize,
    }

    impl RecordingMetaAmsUser {
        pub(crate) fn record(&mut self, meta_ams_indication: MetaAmsIndication) {
            self.indications[self.count] = Some(meta_ams_indication);
            self.count += 1;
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
        #[cfg(feature = "async")]
        pub(crate) failing: bool,
        #[cfg(feature = "async")]
        pub(crate) provider_errors: usize,
    }

    impl RecordingUser {
        fn record_application_data(&mut self, source_module_number: u8, subject_number: i16, context: u32, application_data: Option<&[u8]>) {
            let application_data = application_data.unwrap_or(&[]);

            self.source_module_number = source_module_number;
            self.subject_number = subject_number;
            self.context = context;
            self.application_data[..application_data.len()].copy_from_slice(application_data);
            self.application_data_length = application_data.len();
        }
    }

    impl RecordingUser {
        pub(crate) fn record(&mut self, indication: Indication<'_>) {
            match indication {
                Indication::MessageIndication(message_indication) => {
                    self.record_application_data(message_indication.module_number_of_source, message_indication.subject_number, message_indication.context.unwrap_or(0), message_indication.application_data);
                    self.message_count += 1;
                },
                Indication::QueryIndication(query_indication) => {
                    self.record_application_data(query_indication.module_number_of_source, query_indication.subject_number, query_indication.context, query_indication.application_data);
                    self.query_count += 1;
                },
                Indication::ReplyIndication(reply_indication) => {
                    self.record_application_data(reply_indication.module_number_of_source, reply_indication.subject_number, reply_indication.context, reply_indication.application_data);
                    self.reply_count += 1;
                },
                Indication::FaultIndication(fault_indication) => {
                    self.faults[self.fault_count] = Some(fault_indication.fault_expression);
                    self.fault_count += 1;
                },
                Indication::RegisterIndication(_) => self.register_count += 1,
                Indication::UnregisterIndication(_) => self.unregister_count += 1,
                Indication::AssertInvitationIndication(_) => self.assert_invitation_count += 1,
                Indication::CancelInvitationIndication(_) => self.cancel_invitation_count += 1,
                Indication::AssertSubscriptionIndication(_) => self.assert_subscription_count += 1,
                Indication::CancelSubscriptionIndication(_) => self.cancel_subscription_count += 1,
                Indication::ModuleIsDeadIndication(_) => self.module_is_dead_count += 1,
            }
        }
    }

    pub(crate) struct ModuleRecorder {
        pub(crate) lower_layer: RecordingLowerLayer,
        pub(crate) meta_ams_lower_layer: QueueLowerLayer,
        pub(crate) user: RecordingUser,
    }

    impl ModuleRecorder {
        pub(crate) fn new(module_number: u8) -> Self {
            Self {
                lower_layer: RecordingLowerLayer::new(),
                meta_ams_lower_layer: QueueLowerLayer::new(20 + u32::from(module_number)),
                user: RecordingUser::default(),
            }
        }

        pub(crate) fn record<ApplicationData: AsRef<[u8]>>(&mut self, mut module_outputs: ModuleOutputs<'_, '_, TestManagementInformationBase, TestClock, u32, ApplicationData>) -> Result<(), ModuleError<()>> {
            loop {
                let transmitted = match module_outputs.poll() {
                    Ok(Some(ModuleOutput::TransportRequest(transport_request))) => self.lower_layer.record(&transport_request),
                    Ok(Some(ModuleOutput::MetaAmsTransportRequest(transport_request))) => self.meta_ams_lower_layer.record(&transport_request),
                    Ok(Some(ModuleOutput::Indication(indication))) => {
                        self.user.record(indication);

                        true
                    },
                    Ok(None) => return Ok(()),
                    Err(module_error) => return Err(module_error),
                };

                if !transmitted {
                    self.user.record(Indication::FaultIndication(module_outputs.transmission_failed()));
                }
            }
        }

        pub(crate) fn record_indication(&mut self, indication: Result<Option<Indication<'_>>, ModuleError<()>>) -> Result<(), ModuleError<()>> {
            match indication {
                Ok(Some(indication)) => {
                    self.user.record(indication);

                    Ok(())
                },
                Ok(None) => Ok(()),
                Err(module_error) => Err(module_error),
            }
        }
    }

    pub(crate) struct MetaAmsRecorder {
        pub(crate) lower_layer: QueueLowerLayer,
        pub(crate) user: RecordingMetaAmsUser,
    }

    impl MetaAmsRecorder {
        pub(crate) fn new(source: u32) -> Self {
            Self {
                lower_layer: QueueLowerLayer::new(source),
                user: RecordingMetaAmsUser::default(),
            }
        }

        pub(crate) fn record_registrar_outputs(&mut self, mut registrar_outputs: RegistrarOutputs<'_, '_, u32, ()>) -> Result<(), RegistrarError<()>> {
            loop {
                let transmitted = match registrar_outputs.poll() {
                    Ok(Some(RegistrarOutput::TransportRequest(transport_request))) => self.lower_layer.record(&transport_request),
                    Ok(Some(RegistrarOutput::MetaAmsIndication(meta_ams_indication))) => {
                        self.user.record(meta_ams_indication);

                        true
                    },
                    Ok(None) => return Ok(()),
                    Err(registrar_error) => return Err(registrar_error),
                };

                if !transmitted {
                    self.user.record(registrar_outputs.transmission_failed());
                }
            }
        }

        pub(crate) fn record_configuration_server_outputs(&mut self, mut configuration_server_outputs: ConfigurationServerOutputs<'_, '_, u32, ()>) -> Result<(), ConfigurationServerError<()>> {
            loop {
                let transmitted = match configuration_server_outputs.poll() {
                    Ok(Some(ConfigurationServerOutput::TransportRequest(transport_request))) => self.lower_layer.record(&transport_request),
                    Ok(Some(ConfigurationServerOutput::MetaAmsIndication(meta_ams_indication))) => {
                        self.user.record(meta_ams_indication);

                        true
                    },
                    Ok(None) => return Ok(()),
                    Err(configuration_server_error) => return Err(configuration_server_error),
                };

                if !transmitted {
                    self.user.record(configuration_server_outputs.transmission_failed());
                }
            }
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

    pub(crate) type TestModule<'s> = Module<'s, TestManagementInformationBase, TestClock, u32>;
    pub(crate) type TestRegistrar<'s> = Registrar<'s, TestManagementInformationBase, TestClock, u32>;
    pub(crate) type TestConfigurationServer<'s> = ConfigurationServer<'s, TestManagementInformationBase, TestClock, u32>;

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

            Module::new(TestManagementInformationBase, TestClock { now: Duration::ZERO }, module_state, meta_ams_module_state, meta_ams_configuration(checksum_flag), outbox, &mut self.transmission_buffer, &mut self.envelope_buffer, &mut self.reception_buffer)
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

            Registrar::new(TestManagementInformationBase, TestClock { now: Duration::ZERO }, registrar_state, meta_ams_configuration(true), outbox)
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

            ConfigurationServer::new(TestManagementInformationBase, TestClock { now: Duration::ZERO }, configuration_server_state, meta_ams_configuration(true), outbox)
        }
    }

    #[derive(Default)]
    pub(crate) struct RecordingLocalModule {
        pub(crate) assert_subscription_requests: [Option<AssertSubscriptionRequest>; 8],
        pub(crate) assert_subscription_count: usize,
        pub(crate) cancel_subscription_requests: [Option<CancelSubscriptionRequest>; 8],
        pub(crate) cancel_subscription_count: usize,
        pub(crate) send_count: usize,
        pub(crate) last_send: Option<(u16, u16, u8, i16)>,
        pub(crate) last_application_data: [[u8; 16]; 8],
        pub(crate) last_application_data_length: usize,
        #[cfg(feature = "async")]
        pub(crate) failing: bool,
        #[cfg(feature = "async")]
        pub(crate) provider_errors: usize,
    }

    impl RecordingLocalModule {
        pub(crate) fn last_application_data(&self) -> &[u8] {
            &self.last_application_data.as_flattened()[..self.last_application_data_length]
        }

        pub(crate) fn record_assert_subscription_request(&mut self, assert_subscription_request: AssertSubscriptionRequest) {
            self.assert_subscription_requests[self.assert_subscription_count] = Some(assert_subscription_request);
            self.assert_subscription_count += 1;
        }

        pub(crate) fn record_cancel_subscription_request(&mut self, cancel_subscription_request: CancelSubscriptionRequest) {
            self.cancel_subscription_requests[self.cancel_subscription_count] = Some(cancel_subscription_request);
            self.cancel_subscription_count += 1;
        }

        pub(crate) fn record_send_request(&mut self, send_request: SendRequest<&[u8]>) {
            let application_data = send_request.application_data.unwrap();

            self.last_send = Some((send_request.continuum_number_of_destination, send_request.unit_number_of_destination, send_request.module_number_of_destination, send_request.subject_number));
            self.last_application_data.as_flattened_mut()[..application_data.len()].copy_from_slice(application_data);
            self.last_application_data_length = application_data.len();
            self.send_count += 1;
        }
    }

    pub(crate) struct RemoteAmsRecorder {
        pub(crate) channel: QueueLowerLayer,
        pub(crate) local_module: RecordingLocalModule,
    }

    impl RemoteAmsRecorder {
        pub(crate) fn new(address: u32) -> Self {
            Self {
                channel: QueueLowerLayer::new(address),
                local_module: RecordingLocalModule::default(),
            }
        }

        pub(crate) fn record(&mut self, mut remote_ams_gateway_outputs: RemoteAmsGatewayOutputs<'_, '_, u32, ()>) -> Result<(), RemoteAmsGatewayError<()>> {
            let local_module = &mut self.local_module;

            loop {
                match remote_ams_gateway_outputs.poll() {
                    Ok(Some(RemoteAmsGatewayOutput::TransportRequest(transport_request))) => assert!(self.channel.record(&transport_request)),
                    Ok(Some(RemoteAmsGatewayOutput::AssertSubscriptionRequest(assert_subscription_request))) => local_module.record_assert_subscription_request(assert_subscription_request),
                    Ok(Some(RemoteAmsGatewayOutput::CancelSubscriptionRequest(cancel_subscription_request))) => local_module.record_cancel_subscription_request(cancel_subscription_request),
                    Ok(Some(RemoteAmsGatewayOutput::SendRequest(send_request))) => local_module.record_send_request(send_request),
                    Ok(None) => return Ok(()),
                    Err(remote_ams_gateway_error) => return Err(remote_ams_gateway_error),
                }
            }
        }
    }

    pub(crate) type TestRemoteAmsGateway<'s> = RemoteAmsGateway<'s, TestRemoteAmsManagementInformationBase>;

    pub(crate) fn remote_ams_gateway(remote_ams_pools: &mut RemoteAmsPools, management_information_base: TestRemoteAmsManagementInformationBase) -> TestRemoteAmsGateway<'_> {
        let (remote_ams_gateway_state, outbox) = remote_ams_pools.parts();

        RemoteAmsGateway::new(management_information_base, remote_ams_gateway_state, BEST_EFFORT, false, outbox)
    }

    pub(crate) fn deliver_between_gateways(first_gateway: &mut TestRemoteAmsGateway<'_>, first_recorder: &mut RemoteAmsRecorder, second_gateway: &mut TestRemoteAmsGateway<'_>, second_recorder: &mut RemoteAmsRecorder) -> usize {
        let mut delivered = 0;

        loop {
            if let Some(message) = first_recorder.channel.messages.iter_mut().find_map(|entry| entry.take()) {
                let transport_indication = TransportIndication::new(&message.meta_ams_protocol_data_unit[..message.length], message.source, 0);

                assert_eq!(second_recorder.record(second_gateway.transport_indication(transport_indication)), Ok(()));
            } else if let Some(message) = second_recorder.channel.messages.iter_mut().find_map(|entry| entry.take()) {
                let transport_indication = TransportIndication::new(&message.meta_ams_protocol_data_unit[..message.length], message.source, 0);

                assert_eq!(first_recorder.record(first_gateway.transport_indication(transport_indication)), Ok(()));
            } else {
                return delivered;
            }

            delivered += 1;
        }
    }

    pub(crate) struct Network<'n, 's> {
        pub(crate) configuration_server: &'n mut TestConfigurationServer<'s>,
        pub(crate) configuration_server_recorder: MetaAmsRecorder,
        pub(crate) registrar: &'n mut TestRegistrar<'s>,
        pub(crate) registrar_recorder: MetaAmsRecorder,
        pub(crate) modules: [&'n mut TestModule<'s>; 2],
        pub(crate) module_recorders: [ModuleRecorder; 2],
    }

    impl Network<'_, '_> {
        pub(crate) fn set_time(&mut self, now: Duration) {
            self.configuration_server.clock.now = now;
            self.registrar.clock.now = now;

            for module in self.modules.iter_mut() {
                module.clock.now = now;
            }
        }

        pub(crate) fn expire_timers(&mut self) {
            assert_eq!(self.configuration_server_recorder.record_configuration_server_outputs(self.configuration_server.expire_timers()), Ok(()));
            assert_eq!(self.registrar_recorder.record_registrar_outputs(self.registrar.expire_timers()), Ok(()));

            for (module, module_recorder) in self.modules.iter_mut().zip(self.module_recorders.iter_mut()) {
                assert_eq!(module_recorder.record(module.expire_timers()), Ok(()));
            }
        }

        fn take(&mut self) -> Option<QueuedMessage> {
            let [first_module_recorder, second_module_recorder] = &mut self.module_recorders;
            let lower_layers = [&mut self.configuration_server_recorder.lower_layer, &mut self.registrar_recorder.lower_layer, &mut first_module_recorder.meta_ams_lower_layer, &mut second_module_recorder.meta_ams_lower_layer];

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
                    CONFIGURATION_SERVER_ADDRESS => assert_eq!(self.configuration_server_recorder.record_configuration_server_outputs(self.configuration_server.transport_indication(transport_indication)), Ok(())),
                    REGISTRAR_ADDRESS => assert_eq!(self.registrar_recorder.record_registrar_outputs(self.registrar.transport_indication(transport_indication)), Ok(())),
                    21 => assert_eq!(self.module_recorders[0].record(self.modules[0].meta_ams_transport_indication(transport_indication)), Ok(())),
                    22 => assert_eq!(self.module_recorders[1].record(self.modules[1].meta_ams_transport_indication(transport_indication)), Ok(())),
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
        let mut first_module_recorder = ModuleRecorder::new(1);
        let mut second_module_recorder = ModuleRecorder::new(2);

        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 2, Some(&[1, 2]), Some(3)).unwrap();

        assert_eq!(first_module_recorder.record(first_module.send_request(send_request)), Ok(()));
        assert_eq!(first_module_recorder.lower_layer.addresses[0], 200);

        let transport_indication = TransportIndication::new(first_module_recorder.lower_layer.transport_service_data_unit(0), 100u32, 6);

        assert_eq!(second_module_recorder.record_indication(second_module.transport_indication(transport_indication)), Ok(()));
        assert_eq!(second_module_recorder.user.message_count, 1);
        assert_eq!(second_module_recorder.user.source_module_number, 1);
        assert_eq!(second_module_recorder.user.context, 3);
        assert_eq!(&second_module_recorder.user.application_data[..second_module_recorder.user.application_data_length], &[1, 2]);

        let publish_request = PublishRequest::new(6, None, None, 1, Some(&[7]), None).unwrap();

        assert_eq!(first_module_recorder.record(first_module.publish_request(publish_request)), Ok(()));

        let transport_indication = TransportIndication::new(first_module_recorder.lower_layer.transport_service_data_unit(1), 100u32, 6);

        assert_eq!(second_module_recorder.record_indication(second_module.transport_indication(transport_indication)), Ok(()));
        assert_eq!(second_module_recorder.user.message_count, 2);
        assert_eq!(second_module_recorder.user.subject_number, 6);

        let query_request = QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 1, Some(&[8]), None, 11).unwrap();

        assert_eq!(first_module_recorder.record(first_module.query_request(query_request)), Ok(()));

        let transport_indication = TransportIndication::new(first_module_recorder.lower_layer.transport_service_data_unit(2), 100u32, 6);

        assert_eq!(second_module_recorder.record_indication(second_module.transport_indication(transport_indication)), Ok(()));
        assert_eq!(second_module_recorder.user.query_count, 1);
        assert_eq!(second_module_recorder.user.context, 11);

        let reply_request = ReplyRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 1, 5, None, None, 1, Some(&[9]), 11).unwrap();

        assert_eq!(second_module_recorder.record(second_module.reply_request(reply_request)), Ok(()));
        assert_eq!(second_module_recorder.lower_layer.addresses[0], 100);
        assert!(first_module.module_state.is_pending_query(11));

        let transport_indication = TransportIndication::new(second_module_recorder.lower_layer.transport_service_data_unit(0), 200u32, 6);

        assert_eq!(first_module_recorder.record_indication(first_module.transport_indication(transport_indication)), Ok(()));
        assert_eq!(first_module_recorder.user.reply_count, 1);
        assert_eq!(&first_module_recorder.user.application_data[..first_module_recorder.user.application_data_length], &[9]);
        assert!(!first_module.module_state.is_pending_query(11));
        assert_eq!(first_module_recorder.user.fault_count, 0);
        assert_eq!(second_module_recorder.user.fault_count, 0);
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
            configuration_server_recorder: MetaAmsRecorder::new(CONFIGURATION_SERVER_ADDRESS),
            registrar: &mut registrar,
            registrar_recorder: MetaAmsRecorder::new(REGISTRAR_ADDRESS),
            modules: [&mut first_module, &mut second_module],
            module_recorders: [ModuleRecorder::new(1), ModuleRecorder::new(2)],
        };

        network.expire_timers();
        network.deliver();

        assert_eq!(network.registrar.registrar_state.status, RegistrarStatus::Running);
        assert_eq!(network.registrar.registrar_state.configuration_server_address, Some(CONFIGURATION_SERVER_ADDRESS));
        assert_eq!(network.configuration_server.configuration_server_state.noted_registrar_index(VENTURE_NUMBER, 0), Some(0));

        network.set_time(Duration::from_secs(61));

        let first_delivery_specification = [DeliveryPointSpecification { transport_service_name: b"udp", transport_service_endpoint_specification: b"@:31" }];
        let second_delivery_specification = [DeliveryPointSpecification { transport_service_name: b"udp", transport_service_endpoint_specification: b"@:32" }];
        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, Some(b"@:21"), Some(&first_delivery_specification)).unwrap();

        assert_eq!(network.module_recorders[0].record(network.modules[0].register_request(register_request)), Ok(()));

        network.deliver();

        assert_eq!(network.modules[0].meta_ams_module_state.registration_state, RegistrationState::Registered);
        assert_eq!(network.modules[0].module_state.module_number, 1);
        assert_eq!(network.modules[0].meta_ams_module_state.registrar_address, Some(REGISTRAR_ADDRESS));
        assert_eq!(network.module_recorders[0].user.assert_invitation_count, 1);

        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, Some(b"@:22"), Some(&second_delivery_specification)).unwrap();

        assert_eq!(network.module_recorders[1].record(network.modules[1].register_request(register_request)), Ok(()));

        network.deliver();

        assert_eq!(network.modules[1].meta_ams_module_state.registration_state, RegistrationState::Registered);
        assert_eq!(network.modules[1].module_state.module_number, 2);
        assert_eq!(network.module_recorders[0].user.register_count, 1);
        assert_eq!(network.module_recorders[1].user.register_count, 1);
        assert_eq!(network.module_recorders[0].user.assert_invitation_count, 2);
        assert_eq!(network.module_recorders[1].user.assert_invitation_count, 2);
        assert_eq!(network.modules[0].module_state.noted_module_index(0, 2), Some(0));
        assert_eq!(network.modules[1].module_state.noted_module_index(0, 1), Some(0));

        let assert_subscription_request = AssertSubscriptionRequest::new(5, BEST_EFFORT, None, None, LOCAL_CONTINUUM_NUMBER, 0, 0).unwrap();

        assert_eq!(network.module_recorders[1].record(network.modules[1].assert_subscription_request(assert_subscription_request)), Ok(()));

        network.deliver();

        assert_eq!(network.module_recorders[0].user.assert_subscription_count, 1);
        assert_eq!(network.module_recorders[1].user.assert_subscription_count, 1);

        let publish_request = PublishRequest::new(5, None, None, 1, Some(&[4]), None).unwrap();

        assert_eq!(network.module_recorders[0].record(network.modules[0].publish_request(publish_request)), Ok(()));
        assert_eq!(network.module_recorders[0].lower_layer.count, 1);
        assert_eq!(network.module_recorders[0].lower_layer.addresses[0], 32);

        let [first_module_recorder, second_module_recorder] = &mut network.module_recorders;
        let transport_indication = TransportIndication::new(first_module_recorder.lower_layer.transport_service_data_unit(0), 31u32, 0);

        assert_eq!(second_module_recorder.record_indication(network.modules[1].transport_indication(transport_indication)), Ok(()));
        assert_eq!(network.module_recorders[1].user.message_count, 1);
        assert_eq!(network.module_recorders[1].user.source_module_number, 1);

        let cancel_subscription_request = CancelSubscriptionRequest::new(5, LOCAL_CONTINUUM_NUMBER, 0, 0).unwrap();

        assert_eq!(network.module_recorders[1].record(network.modules[1].cancel_subscription_request(cancel_subscription_request)), Ok(()));

        network.deliver();

        assert_eq!(network.module_recorders[0].user.cancel_subscription_count, 1);
        assert_eq!(network.module_recorders[1].record(network.modules[1].cancel_subscription_request(cancel_subscription_request)), Ok(()));
        assert_eq!(network.module_recorders[1].user.faults[0], Some(FaultExpression::RedundantCancellation));

        network.set_time(Duration::from_secs(81));
        network.expire_timers();

        assert!(network.deliver() > 0);
        assert_eq!(network.modules[0].module_state.noted_module_index(0, 2), Some(0));
        assert_eq!(network.module_recorders[0].user.fault_count, 0);

        assert_eq!(network.module_recorders[1].record(network.modules[1].unregister_request(UnregisterRequest::new(2))), Ok(()));
        assert_eq!(network.modules[1].meta_ams_module_state.registration_state, RegistrationState::Stopped);

        network.deliver();

        assert_eq!(network.module_recorders[0].user.unregister_count, 1);
        assert_eq!(network.module_recorders[0].user.cancel_invitation_count, 1);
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
        let mut first_gateway = remote_ams_gateway(&mut first_pools, TestRemoteAmsManagementInformationBase { local_continuum_number: 1, network_configuration: NetworkConfiguration::Mesh, known_neighbors: &FIRST_GATEWAY_NEIGHBORS });
        let mut second_gateway = remote_ams_gateway(&mut second_pools, TestRemoteAmsManagementInformationBase { local_continuum_number: 2, network_configuration: NetworkConfiguration::Mesh, known_neighbors: &SECOND_GATEWAY_NEIGHBORS });
        let mut first_gateway_recorder = RemoteAmsRecorder::new(1);
        let mut second_gateway_recorder = RemoteAmsRecorder::new(2);

        assert_eq!(first_gateway_recorder.record(first_gateway.declare()), Ok(()));
        assert_eq!(second_gateway_recorder.record(second_gateway.declare()), Ok(()));
        assert_eq!(deliver_between_gateways(&mut first_gateway, &mut first_gateway_recorder, &mut second_gateway, &mut second_gateway_recorder), 2);
        assert_eq!(first_gateway_recorder.local_module.assert_subscription_count, 2);
        assert_eq!(first_gateway_recorder.local_module.assert_subscription_requests[1].unwrap().subject_number, -2);
        assert_eq!(first_gateway.remote_ams_gateway_state.conduit(2), Some(0));
        assert_eq!(second_gateway.remote_ams_gateway_state.conduit(1), Some(0));

        let assert_subscription_indication = AssertSubscriptionIndication::new(2, 0, 5, BEST_EFFORT, 8, 0, 0, 0, 0).unwrap();

        assert_eq!(second_gateway_recorder.record(second_gateway.assert_subscription_indication(assert_subscription_indication)), Ok(()));
        assert_eq!(deliver_between_gateways(&mut first_gateway, &mut first_gateway_recorder, &mut second_gateway, &mut second_gateway_recorder), 1);
        assert_eq!(first_gateway_recorder.local_module.assert_subscription_count, 3);
        assert_eq!(first_gateway_recorder.local_module.assert_subscription_requests[2].unwrap().subject_number, 5);

        let application_data = [0xAB, 0xCD];
        let message_indication = MessageIndication::new(1, 0, 3, 5, 8, 0, 2, Some(&application_data), None).unwrap();

        assert_eq!(first_gateway.register_indication(RegisterIndication::new(3, 0, 3)), Ok(()));
        assert_eq!(first_gateway_recorder.record(first_gateway.message_indication(message_indication)), Ok(()));
        assert_eq!(deliver_between_gateways(&mut first_gateway, &mut first_gateway_recorder, &mut second_gateway, &mut second_gateway_recorder), 1);
        assert_eq!(second_gateway_recorder.local_module.last_send, Some((2, 0, 2, -2)));

        let application_ams_message = ApplicationAmsMessage::new(second_gateway_recorder.local_module.last_application_data()).unwrap();

        assert_eq!(application_ams_message.application_ams_message_header().source_continuum_number(), 1);
        assert_eq!(application_ams_message.application_ams_message_header().source_module_number(), 3);
        assert_eq!(application_ams_message.application_data(), Ok(&application_data[..]));

        let cancel_subscription_indication = CancelSubscriptionIndication::new(2, 0, 5, 0, 0, 0).unwrap();

        assert_eq!(second_gateway_recorder.record(second_gateway.cancel_subscription_indication(cancel_subscription_indication)), Ok(()));
        assert_eq!(deliver_between_gateways(&mut first_gateway, &mut first_gateway_recorder, &mut second_gateway, &mut second_gateway_recorder), 1);
        assert_eq!(first_gateway_recorder.local_module.cancel_subscription_count, 1);
        assert_eq!(first_gateway_recorder.local_module.cancel_subscription_requests[0].unwrap().subject_number, 5);
    }

    #[cfg(feature = "async")]
    mod async_end_to_end {
        use ccsds_io_rs::test_support::block_on;

        use crate::function::registrar_state::RegistrarStatus;
        use crate::function::test::LOCAL_CONTINUUM_NUMBER;
        use crate::function::test::noted_assertion;
        use crate::function::test::noted_module;
        use crate::service::asynchronous_message_service::send_request::SendRequest;
        use crate::service::configuration_server::async_configuration_server::AsyncConfigurationServer;
        use crate::service::module::async_module::AsyncModule;
        use crate::service::registrar::async_registrar::AsyncRegistrar;
        use crate::service::test::CONFIGURATION_SERVER_ADDRESS;
        use crate::service::test::ConfigurationServerPools;
        use crate::service::test::Pools;
        use crate::service::test::REGISTRAR_ADDRESS;
        use crate::service::test::RecordingMetaAmsUser;
        use crate::service::test::RecordingUser;
        use crate::service::test::RegistrarPools;
        use crate::service::test::TestTransport;

        #[test]
        fn exchanges_messages_between_async_modules() {
            let mut first_pools = Pools::new();
            let mut second_pools = Pools::new();

            first_pools.noted_modules[0] = Some(noted_module(0, 2, 3));
            first_pools.noted_invitations[0] = Some(noted_assertion(2, 0));
            second_pools.noted_modules[0] = Some(noted_module(0, 1, 3));
            second_pools.noted_invitations[0] = Some(noted_assertion(1, 0));

            let mut first_async_module = AsyncModule::new(first_pools.module(1, true), TestTransport::new(100), TestTransport::new(21), RecordingUser::default());
            let mut second_async_module = AsyncModule::new(second_pools.module(2, false), TestTransport::new(200), TestTransport::new(22), RecordingUser::default());
            let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 2, Some(&[1u8, 2][..]), Some(3)).unwrap();
            let mut buffer = [0u8; 256];

            assert_eq!(block_on(first_async_module.send_request(send_request)), Ok(()));
            assert_eq!(first_async_module.lower().sent.message(0).destination, 200);

            let message = first_async_module.lower().sent.message(0);

            second_async_module.lower_mut().push(&message.meta_ams_protocol_data_unit[..message.length], 100);

            assert_eq!(block_on(second_async_module.transport_indication(&mut buffer)), Ok(()));
            assert_eq!(second_async_module.user().message_count, 1);
            assert_eq!(second_async_module.user().source_module_number, 1);
            assert_eq!(second_async_module.user().context, 3);
            assert_eq!(&second_async_module.user().application_data[..second_async_module.user().application_data_length], &[1, 2]);
        }

        #[test]
        fn announces_registrar_to_async_configuration_server() {
            let mut registrar_pools = RegistrarPools::new();
            let mut configuration_server_pools = ConfigurationServerPools::new();
            let mut async_registrar = AsyncRegistrar::new(registrar_pools.registrar(0), TestTransport::new(REGISTRAR_ADDRESS), RecordingMetaAmsUser::default());
            let mut async_configuration_server = AsyncConfigurationServer::new(configuration_server_pools.configuration_server(), TestTransport::new(CONFIGURATION_SERVER_ADDRESS), RecordingMetaAmsUser::default());
            let mut buffer = [0u8; 256];

            assert_eq!(block_on(async_registrar.expire_timers()), Ok(()));

            let message = async_registrar.lower().sent.message(0);

            assert_eq!(message.destination, CONFIGURATION_SERVER_ADDRESS);

            async_configuration_server.lower_mut().push(&message.meta_ams_protocol_data_unit[..message.length], REGISTRAR_ADDRESS);

            assert_eq!(block_on(async_configuration_server.transport_indication(&mut buffer)), Ok(()));

            let message = async_configuration_server.lower().sent.message(0);

            assert_eq!(message.destination, REGISTRAR_ADDRESS);

            async_registrar.lower_mut().push(&message.meta_ams_protocol_data_unit[..message.length], CONFIGURATION_SERVER_ADDRESS);

            assert_eq!(block_on(async_registrar.transport_indication(&mut buffer)), Ok(()));
            assert_eq!(async_registrar.registrar().registrar_state.status, RegistrarStatus::Running);
            assert_eq!(async_registrar.registrar().registrar_state.configuration_server_address, Some(CONFIGURATION_SERVER_ADDRESS));
        }
    }
}
