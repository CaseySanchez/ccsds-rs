pub use crate::function::MetaAmsConfiguration;
pub use crate::function::Outbox;
pub use crate::function::announce_procedure::announce_procedure::AnnounceProcedure;
pub use crate::function::configuration_server_interrogation_procedure::configuration_server_interrogation_procedure::ConfigurationServerInterrogationProcedure;
pub use crate::function::heartbeat_procedure::heartbeat_procedure::HeartbeatProcedure;
pub use crate::function::invitation_assertion_procedure::invitation_assertion_procedure::InvitationAssertionProcedure;
pub use crate::function::invitation_cancellation_procedure::invitation_cancellation_procedure::InvitationCancellationProcedure;
pub use crate::function::message_transmission_procedure::message_transmission_procedure::MessageTransmissionProcedure;
pub use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
pub use crate::function::module_registration_procedure::module_registration_procedure::ModuleRegistrationProcedure;
pub use crate::function::module_state::module_state::ModuleState;
pub use crate::function::publish_procedure::publish_procedure::PublishProcedure;
pub use crate::function::query_procedure::query_procedure::QueryProcedure;
pub use crate::function::receive_procedure::receive_procedure::ReceiveProcedure;
pub use crate::function::reconnection_procedure::reconnection_procedure::ReconnectionProcedure;
pub use crate::function::registrar_location_procedure::registrar_location_procedure::RegistrarLocationProcedure;
pub use crate::function::remote_ams_private_message_transmission_procedure::remote_ams_private_message_transmission_procedure::RemoteAmsPrivateMessageTransmissionProcedure;
pub use crate::function::reply_procedure::reply_procedure::ReplyProcedure;
pub use crate::function::resynchronization_procedure::resynchronization_procedure::ResynchronizationProcedure;
pub use crate::function::send_procedure::send_procedure::SendProcedure;
pub use crate::function::subscription_assertion_procedure::subscription_assertion_procedure::SubscriptionAssertionProcedure;
pub use crate::function::subscription_cancellation_procedure::subscription_cancellation_procedure::SubscriptionCancellationProcedure;
pub use crate::function::unregistration_procedure::unregistration_procedure::UnregistrationProcedure;
pub use crate::service::module::Clock;
pub use crate::service::module::ModuleError;

use core::time::Duration;

use crate::function::Destination;
use crate::function::MessageParameters;
use crate::function::MetaAmsIndication;
use crate::function::MetaAmsMessage;
use crate::function::MetaAmsProcedureError;
use crate::function::PrivateMessageTransmission;
use crate::function::heartbeat_procedure::heartbeat_procedure::HeartbeatOutcome;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::message_transmission_procedure::MessageTransmissionProcedureError;
use crate::function::meta_ams_module_state::RegistrationState;
use crate::function::module_state::PendingQuery;
use crate::function::receive_meta_ams_protocol_data_unit;
use crate::function::receive_procedure::ReceiveProcedureError;
use crate::function::receive_procedure::receive_procedure::Reception;
use crate::function::registrar_location_procedure::registrar_location_procedure::RegistrarLocation;
use crate::function::remote_ams_private_message_transmission_procedure::remote_ams_private_message_transmission_procedure::EnvelopeDestination;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
use crate::service::asynchronous_message_service::FLOW_LABEL_DEFAULT;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::Indication;
use crate::service::asynchronous_message_service::PRIORITY_DEFAULT;
use crate::service::asynchronous_message_service::announce_request::AnnounceRequest;
use crate::service::asynchronous_message_service::assert_invitation_request::AssertInvitationRequest;
use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
use crate::service::asynchronous_message_service::cancel_invitation_request::CancelInvitationRequest;
use crate::service::asynchronous_message_service::cancel_subscription_request::CancelSubscriptionRequest;
use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
use crate::service::asynchronous_message_service::publish_request::PublishRequest;
use crate::service::asynchronous_message_service::query_request::QueryRequest;
use crate::service::asynchronous_message_service::register_request::RegisterRequest;
use crate::service::asynchronous_message_service::reply_request::ReplyRequest;
use crate::service::asynchronous_message_service::send_request::SendRequest;
use crate::service::asynchronous_message_service::unregister_request::UnregisterRequest;
use crate::service::transport_service::transport_indication::TransportIndication;
use crate::service::transport_service::transport_request::TransportRequest;

/// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
pub struct Module<'s, ManagementInformationBase, ModuleClock, Address> {
    pub management_information_base: ManagementInformationBase,
    pub clock: ModuleClock,
    pub module_state: ModuleState<'s, Address>,
    pub message_transmission_procedure: MessageTransmissionProcedure,
    pub publish_procedure: PublishProcedure,
    pub remote_ams_private_message_transmission_procedure: RemoteAmsPrivateMessageTransmissionProcedure,
    pub send_procedure: SendProcedure,
    pub query_procedure: QueryProcedure,
    pub reply_procedure: ReplyProcedure,
    pub announce_procedure: AnnounceProcedure,
    pub receive_procedure: ReceiveProcedure,
    pub meta_ams_module_state: MetaAmsModuleState<'s, Address>,
    pub configuration_server_interrogation_procedure: ConfigurationServerInterrogationProcedure,
    pub registrar_location_procedure: RegistrarLocationProcedure<'s>,
    pub module_registration_procedure: ModuleRegistrationProcedure<'s>,
    pub unregistration_procedure: UnregistrationProcedure<'s>,
    pub heartbeat_procedure: HeartbeatProcedure<'s>,
    pub reconnection_procedure: ReconnectionProcedure<'s>,
    pub resynchronization_procedure: ResynchronizationProcedure<'s>,
    pub subscription_assertion_procedure: SubscriptionAssertionProcedure<'s>,
    pub subscription_cancellation_procedure: SubscriptionCancellationProcedure<'s>,
    pub invitation_assertion_procedure: InvitationAssertionProcedure<'s>,
    pub invitation_cancellation_procedure: InvitationCancellationProcedure<'s>,
    pub outbox: Outbox<'s, Address>,
    pub transmission_buffer: &'s mut [u8],
    pub envelope_buffer: &'s mut [u8],
    pub reception_buffer: &'s mut [u8],
}

impl<'s, ManagementInformationBase, ModuleClock, Address> Module<'s, ManagementInformationBase, ModuleClock, Address> {
    /// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
    #[allow(clippy::too_many_arguments)]
    pub fn new(management_information_base: ManagementInformationBase, clock: ModuleClock, module_state: ModuleState<'s, Address>, meta_ams_module_state: MetaAmsModuleState<'s, Address>, meta_ams_configuration: MetaAmsConfiguration<'s>, outbox: Outbox<'s, Address>, transmission_buffer: &'s mut [u8], envelope_buffer: &'s mut [u8], reception_buffer: &'s mut [u8]) -> Self {
        let checksum_flag = meta_ams_configuration.checksum_flag;

        Self {
            management_information_base,
            clock,
            module_state,
            message_transmission_procedure: MessageTransmissionProcedure::new(checksum_flag),
            publish_procedure: PublishProcedure::new(),
            remote_ams_private_message_transmission_procedure: RemoteAmsPrivateMessageTransmissionProcedure::new(checksum_flag),
            send_procedure: SendProcedure::new(),
            query_procedure: QueryProcedure::new(),
            reply_procedure: ReplyProcedure::new(),
            announce_procedure: AnnounceProcedure::new(),
            receive_procedure: ReceiveProcedure::new(),
            meta_ams_module_state,
            configuration_server_interrogation_procedure: ConfigurationServerInterrogationProcedure::new(),
            registrar_location_procedure: RegistrarLocationProcedure::new(meta_ams_configuration),
            module_registration_procedure: ModuleRegistrationProcedure::new(meta_ams_configuration),
            unregistration_procedure: UnregistrationProcedure::new(meta_ams_configuration),
            heartbeat_procedure: HeartbeatProcedure::new(meta_ams_configuration),
            reconnection_procedure: ReconnectionProcedure::new(meta_ams_configuration),
            resynchronization_procedure: ResynchronizationProcedure::new(meta_ams_configuration),
            subscription_assertion_procedure: SubscriptionAssertionProcedure::new(meta_ams_configuration),
            subscription_cancellation_procedure: SubscriptionCancellationProcedure::new(meta_ams_configuration),
            invitation_assertion_procedure: InvitationAssertionProcedure::new(meta_ams_configuration),
            invitation_cancellation_procedure: InvitationCancellationProcedure::new(meta_ams_configuration),
            outbox,
            transmission_buffer,
            envelope_buffer,
            reception_buffer,
        }
    }
}

impl<'s, ManagementInformationBase, ModuleClock, Address> Module<'s, ManagementInformationBase, ModuleClock, Address>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
{
    /// CCSDS 735.1-B-1 - 4.2.5 Module Registration
    pub fn register_request(&mut self, register_request: RegisterRequest<'_>) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address> {
        let now = self.clock.now();

        let result = match self.module_registration_procedure.register(&self.management_information_base, &mut self.meta_ams_module_state, &mut self.module_state, &register_request, &mut self.outbox) {
            Ok(true) if self.meta_ams_module_state.registrar_address.is_some() => self.module_registration_procedure.request_registration(&self.management_information_base, &mut self.meta_ams_module_state, &self.module_state, now, &mut self.outbox),
            Ok(true) => self.locate_registrar(now),
            Ok(false) => Ok(()),
            Err(meta_ams_procedure_error) => Err(meta_ams_procedure_error),
        };

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.2.6 Unregistration
    pub fn unregister_request(&mut self, _unregister_request: UnregisterRequest) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return ModuleOutputs::new(self);
        }

        let now = self.clock.now();
        let result = self.unregistration_procedure.unregister(&self.management_information_base, &mut self.meta_ams_module_state, &self.module_state, now, &mut self.outbox);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.2.12 Invitation Assertion
    pub fn assert_invitation_request(&mut self, assert_invitation_request: AssertInvitationRequest) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return ModuleOutputs::new(self);
        }

        let now = self.clock.now();
        let result = self.invitation_assertion_procedure.assert_invitation(&self.management_information_base, &self.meta_ams_module_state, &mut self.module_state, &assert_invitation_request, now, &mut self.outbox);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.2.13 Invitation Cancellation
    pub fn cancel_invitation_request(&mut self, cancel_invitation_request: CancelInvitationRequest) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return ModuleOutputs::new(self);
        }

        let now = self.clock.now();
        let result = self.invitation_cancellation_procedure.cancel(&self.management_information_base, &self.meta_ams_module_state, &mut self.module_state, &cancel_invitation_request, now, &mut self.outbox);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.2.10 Subscription Assertion
    pub fn assert_subscription_request(&mut self, assert_subscription_request: AssertSubscriptionRequest) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return ModuleOutputs::new(self);
        }

        let now = self.clock.now();
        let result = self.subscription_assertion_procedure.assert_subscription(&self.management_information_base, &self.meta_ams_module_state, &mut self.module_state, &assert_subscription_request, now, &mut self.outbox);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.2.11 Subscription Cancellation
    pub fn cancel_subscription_request(&mut self, cancel_subscription_request: CancelSubscriptionRequest) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return ModuleOutputs::new(self);
        }

        let now = self.clock.now();
        let result = self.subscription_cancellation_procedure.cancel(&self.management_information_base, &self.meta_ams_module_state, &mut self.module_state, &cancel_subscription_request, now, &mut self.outbox);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.3.2 Publish
    pub fn publish_request<ApplicationData: AsRef<[u8]>>(&mut self, publish_request: PublishRequest<ApplicationData>) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData> {
        let mut module_outputs = ModuleOutputs::new(self);

        module_outputs.message_request = Some(MessageRequest::Publish(publish_request));
        module_outputs.message_transmission = Some(MessageTransmission::Destinations { destination_index: 0 });

        module_outputs
    }

    /// CCSDS 735.1-B-1 - 4.3.4 Send
    pub fn send_request<ApplicationData: AsRef<[u8]>>(&mut self, send_request: SendRequest<ApplicationData>) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData> {
        let private_message_transmission = self.send_procedure.send(&self.management_information_base, &self.module_state, &send_request);

        let envelope_destination = EnvelopeDestination {
            control_code: ControlCode::SendOnReception,
            continuum_number: send_request.continuum_number_of_destination,
            unit_number: send_request.unit_number_of_destination,
            destination_identifier_number: send_request.module_number_of_destination,
        };

        self.transmit_privately(MessageRequest::Send(send_request), private_message_transmission, envelope_destination)
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    pub fn query_request<ApplicationData: AsRef<[u8]>>(&mut self, query_request: QueryRequest<ApplicationData>) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData> {
        let private_message_transmission = self.query_procedure.query(&self.management_information_base, &self.module_state, &query_request);

        if private_message_transmission.is_ok() {
            let deadline = match query_request.term {
                Some(term) if !term.is_zero() => Some(self.clock.now() + term),
                _ => None,
            };

            if let Err(module_state_error) = self.module_state.note_pending_query(PendingQuery { context: query_request.context, deadline }) {
                let mut module_outputs = ModuleOutputs::new(self);

                module_outputs.module_error = Some(ModuleError::ModuleStateError(module_state_error));

                return module_outputs;
            }
        }

        let envelope_destination = EnvelopeDestination {
            control_code: ControlCode::SendOnReception,
            continuum_number: query_request.continuum_number_of_destination,
            unit_number: query_request.unit_number_of_destination,
            destination_identifier_number: query_request.module_number_of_destination,
        };

        self.transmit_privately(MessageRequest::Query(query_request), private_message_transmission, envelope_destination)
    }

    /// CCSDS 735.1-B-1 - 4.3.6 Reply
    pub fn reply_request<ApplicationData: AsRef<[u8]>>(&mut self, reply_request: ReplyRequest<ApplicationData>) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData> {
        let private_message_transmission = self.reply_procedure.reply(&self.management_information_base, &self.module_state, &reply_request);

        let envelope_destination = EnvelopeDestination {
            control_code: ControlCode::SendOnReception,
            continuum_number: reply_request.continuum_number_of_destination,
            unit_number: reply_request.unit_number_of_destination,
            destination_identifier_number: reply_request.module_number_of_destination,
        };

        self.transmit_privately(MessageRequest::Reply(reply_request), private_message_transmission, envelope_destination)
    }

    /// CCSDS 735.1-B-1 - 4.3.7 Announce
    pub fn announce_request<ApplicationData: AsRef<[u8]>>(&mut self, announce_request: AnnounceRequest<ApplicationData>) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData> {
        let mut module_outputs = ModuleOutputs::new(self);

        module_outputs.message_request = Some(MessageRequest::Announce(announce_request));
        module_outputs.message_transmission = Some(MessageTransmission::Destinations { destination_index: 0 });

        module_outputs
    }

    /// CCSDS 735.1-B-1 - 4.3.8 Receive
    pub fn transport_indication(&mut self, transport_indication: TransportIndication<'_, Address>) -> Result<Option<Indication<'_>>, ModuleError<ManagementInformationBase::Error>> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return Ok(None);
        }

        match self.receive_procedure.receive(&self.management_information_base, &mut self.module_state, transport_indication.transport_service_data_unit, &mut *self.reception_buffer) {
            Ok(Reception::MessageIndication(message_indication)) => Ok(Some(Indication::MessageIndication(message_indication))),
            Ok(Reception::QueryIndication(query_indication)) => Ok(Some(Indication::QueryIndication(query_indication))),
            Ok(Reception::ReplyIndication(reply_indication)) => Ok(Some(Indication::ReplyIndication(reply_indication))),
            Err(ReceiveProcedureError::Fault(fault_expression)) => Ok(Some(Indication::FaultIndication(FaultIndication::new(fault_expression)))),
            Err(ReceiveProcedureError::ApplicationAmsMessageError(_)) => Ok(None),
            Err(receive_procedure_error) => Err(ModuleError::ReceiveProcedureError(receive_procedure_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn meta_ams_transport_indication(&mut self, transport_indication: TransportIndication<'_, Address>) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return ModuleOutputs::new(self);
        }

        let meta_ams_message = match receive_meta_ams_protocol_data_unit(&self.management_information_base, transport_indication.transport_service_data_unit) {
            Ok(meta_ams_message) => meta_ams_message,
            Err(_) => return ModuleOutputs::new(self),
        };

        let now = self.clock.now();
        let result = self.receive_meta_ams_message(&meta_ams_message, transport_indication.source_transport_service_address, now);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    pub fn expire_timers(&mut self) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return ModuleOutputs::new(self);
        }

        let now = self.clock.now();
        let result = self.expire_meta_ams_timers(now);
        let mut module_outputs = self.conclude(result);

        if module_outputs.module_error.is_none() {
            module_outputs.query_time = Some(now);
        }

        module_outputs
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    pub fn next_expiration(&self) -> Option<Duration> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return None;
        }

        let registration = self.module_registration_procedure.next_expiration(&self.meta_ams_module_state);
        let interrogation = match &self.meta_ams_module_state.interrogation {
            Some(interrogation) => self.configuration_server_interrogation_procedure.next_expiration(&self.management_information_base, interrogation),
            None => None,
        };
        let heartbeat = self.heartbeat_procedure.next_module_expiration(&self.management_information_base, &self.meta_ams_module_state);
        let queries = self.module_state.pending_queries.iter().flatten().filter_map(|pending_query| pending_query.deadline);

        registration.into_iter().chain(interrogation).chain(heartbeat).chain(queries).min()
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    fn receive_meta_ams_message(&mut self, meta_ams_message: &MetaAmsMessage<'_>, source_address: Address, now: Duration) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let management_information_base = &self.management_information_base;
        let meta_ams_module_state = &mut self.meta_ams_module_state;
        let module_state = &mut self.module_state;
        let outbox = &mut self.outbox;

        match meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type {
            MetaAmsProtocolDataUnitType::CellSpecification => match self.registrar_location_procedure.receive_cell_specification(management_information_base, meta_ams_module_state, meta_ams_message, source_address) {
                Ok(Some(registrar_location)) => self.conclude_registrar_location(registrar_location, now),
                Ok(None) => Ok(()),
                Err(meta_ams_procedure_error) => Err(meta_ams_procedure_error),
            },
            MetaAmsProtocolDataUnitType::RegistrarUnknown => match self.registrar_location_procedure.receive_registrar_unknown(meta_ams_module_state, meta_ams_message, source_address) {
                Some(registrar_location) => self.conclude_registrar_location(registrar_location, now),
                None => Ok(()),
            },
            MetaAmsProtocolDataUnitType::Rejection => self.module_registration_procedure.receive_rejection(meta_ams_module_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::YouAreIn => self.module_registration_procedure.receive_you_are_in(management_information_base, meta_ams_module_state, module_state, meta_ams_message, now, outbox),
            MetaAmsProtocolDataUnitType::IAmStarting | MetaAmsProtocolDataUnitType::ModuleHasStarted => self.module_registration_procedure.note_module(management_information_base, meta_ams_module_state, module_state, meta_ams_message, now, outbox),
            MetaAmsProtocolDataUnitType::IAmHere => self.module_registration_procedure.note_modules(management_information_base, meta_ams_module_state, module_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::IAmStopping => self.unregistration_procedure.receive_i_am_stopping(meta_ams_module_state, module_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::Heartbeat => {
                self.heartbeat_procedure.receive_module_heartbeat(meta_ams_module_state, now);

                Ok(())
            },
            MetaAmsProtocolDataUnitType::YouAreDead => self.reconnection_procedure.receive_you_are_dead(meta_ams_module_state, outbox),
            MetaAmsProtocolDataUnitType::Reconnected => {
                self.reconnection_procedure.receive_reconnected(meta_ams_module_state, meta_ams_message, now);

                Ok(())
            },
            MetaAmsProtocolDataUnitType::CellStatus => self.resynchronization_procedure.receive_cell_status(management_information_base, meta_ams_module_state, module_state, meta_ams_message, now, outbox),
            MetaAmsProtocolDataUnitType::ModuleStatus => self.resynchronization_procedure.receive_module_status(management_information_base, meta_ams_module_state, module_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::Subscribe => self.subscription_assertion_procedure.receive(management_information_base, meta_ams_module_state, module_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::Unsubscribe => self.subscription_cancellation_procedure.receive(meta_ams_module_state, module_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::Invite => self.invitation_assertion_procedure.receive(management_information_base, meta_ams_module_state, module_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::Disinvite => self.invitation_cancellation_procedure.receive(meta_ams_module_state, module_state, meta_ams_message, outbox),
            _ => Ok(()),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.4 Registrar Location
    fn locate_registrar(&mut self, now: Duration) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let query_number = self.meta_ams_module_state.next_query_number();

        match self.configuration_server_interrogation_procedure.interrogate(&self.management_information_base, self.meta_ams_module_state.configuration_server_address.as_ref(), query_number, now) {
            Some((interrogation, address)) => {
                self.meta_ams_module_state.interrogation = Some(interrogation);

                self.registrar_location_procedure.query(&self.management_information_base, &self.meta_ams_module_state, &self.module_state, address, query_number, now, &mut self.outbox)
            },
            None => self.conclude_registrar_location(RegistrarLocation::Failed, now),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.4 Registrar Location
    fn conclude_registrar_location(&mut self, registrar_location: RegistrarLocation, now: Duration) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        match (self.meta_ams_module_state.registration_state, registrar_location) {
            (RegistrationState::LocatingRegistrar, RegistrarLocation::Succeeded) => self.module_registration_procedure.request_registration(&self.management_information_base, &mut self.meta_ams_module_state, &self.module_state, now, &mut self.outbox),
            (RegistrationState::LocatingRegistrar, RegistrarLocation::Failed) => self.module_registration_procedure.abandon(&mut self.meta_ams_module_state, FaultExpression::RegistrarLocationFailed, &mut self.outbox),
            (RegistrationState::Reconnecting, RegistrarLocation::Succeeded) => self.reconnection_procedure.reconnect(&self.management_information_base, &mut self.meta_ams_module_state, &self.module_state, now, &mut self.outbox),
            (RegistrationState::Reconnecting, RegistrarLocation::Failed) => self.reconnection_procedure.terminate(&mut self.meta_ams_module_state),
            _ => Ok(()),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    fn expire_meta_ams_timers(&mut self, now: Duration) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        if let Err(meta_ams_procedure_error) = self.module_registration_procedure.expire(&mut self.meta_ams_module_state, now, &mut self.outbox) {
            return Err(meta_ams_procedure_error);
        }

        if let Some(mut interrogation) = self.meta_ams_module_state.interrogation {
            let address = self.configuration_server_interrogation_procedure.iterate(&self.management_information_base, &mut interrogation, now);

            self.meta_ams_module_state.interrogation = Some(interrogation);

            if let Some(address) = address
                && let Err(meta_ams_procedure_error) = self.registrar_location_procedure.query(&self.management_information_base, &self.meta_ams_module_state, &self.module_state, address, interrogation.query_number, now, &mut self.outbox)
            {
                return Err(meta_ams_procedure_error);
            }
        }

        match self.heartbeat_procedure.beat_module(&self.management_information_base, &mut self.meta_ams_module_state, &self.module_state, now, &mut self.outbox) {
            Ok(HeartbeatOutcome::Reconnect) => {
                self.meta_ams_module_state.registration_state = RegistrationState::Reconnecting;

                self.locate_registrar(now)
            },
            Ok(_) => Ok(()),
            Err(meta_ams_procedure_error) => Err(meta_ams_procedure_error),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    fn conclude(&mut self, result: Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>>) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address> {
        let module_error = match result {
            Ok(()) => None,
            Err(MetaAmsProcedureError::SupplementaryDataError(_) | MetaAmsProcedureError::InvalidSupplementaryDataLength | MetaAmsProcedureError::InvalidMetaAmsEndpointName) => {
                self.outbox.clear();

                None
            },
            Err(meta_ams_procedure_error) => {
                self.outbox.clear();

                Some(ModuleError::MetaAmsProcedureError(meta_ams_procedure_error))
            },
        };

        let mut module_outputs = ModuleOutputs::new(self);

        module_outputs.module_error = module_error;

        module_outputs
    }

    /// CCSDS 735.1-B-1 - 4.3.4 Send
    fn transmit_privately<ApplicationData: AsRef<[u8]>>(&mut self, message_request: MessageRequest<ApplicationData>, private_message_transmission: Result<PrivateMessageTransmission, FaultExpression>, envelope_destination: EnvelopeDestination) -> ModuleOutputs<'_, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData> {
        let mut module_outputs = ModuleOutputs::new(self);

        module_outputs.message_request = Some(message_request);

        match private_message_transmission {
            Ok(PrivateMessageTransmission::Local(destination)) => module_outputs.message_transmission = Some(MessageTransmission::Destination(destination)),
            Ok(PrivateMessageTransmission::RemoteAms) => module_outputs.message_transmission = Some(MessageTransmission::RemoteAms(envelope_destination)),
            Err(fault_expression) => module_outputs.fault_expression = Some(fault_expression),
        }

        module_outputs
    }
}

/// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleOutput<'o, Address> {
    TransportRequest(TransportRequest<'o, Address>),
    MetaAmsTransportRequest(TransportRequest<'o, Address>),
    Indication(Indication<'o>),
}

/// CCSDS 735.1-B-1 - 3.1.1 Summary of Primitives
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MessageRequest<ApplicationData> {
    Publish(PublishRequest<ApplicationData>),
    Send(SendRequest<ApplicationData>),
    Query(QueryRequest<ApplicationData>),
    Reply(ReplyRequest<ApplicationData>),
    Announce(AnnounceRequest<ApplicationData>),
}

impl<ApplicationData: AsRef<[u8]>> MessageRequest<ApplicationData> {
    /// CCSDS 735.1-B-1 - 3.1.5.5 Additional Comments
    fn priority(&self) -> Option<u8> {
        match self {
            MessageRequest::Publish(publish_request) => publish_request.priority,
            MessageRequest::Send(send_request) => send_request.priority,
            MessageRequest::Query(query_request) => query_request.priority,
            MessageRequest::Reply(reply_request) => reply_request.priority,
            MessageRequest::Announce(announce_request) => announce_request.priority,
        }
    }

    /// CCSDS 735.1-B-1 - 3.1.5.5 Additional Comments
    fn flow_label(&self) -> Option<u8> {
        match self {
            MessageRequest::Publish(publish_request) => publish_request.flow_label,
            MessageRequest::Send(send_request) => send_request.flow_label,
            MessageRequest::Query(query_request) => query_request.flow_label,
            MessageRequest::Reply(reply_request) => reply_request.flow_label,
            MessageRequest::Announce(announce_request) => announce_request.flow_label,
        }
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    fn message_parameters(&self, source_continuum_number: u16, source_unit_number: u16, source_module_number: u8) -> MessageParameters<'_> {
        let (message_type, subject_number, context_number, application_data) = match self {
            MessageRequest::Publish(publish_request) => (MessageType::Unary, publish_request.subject_number, publish_request.context.unwrap_or(0), &publish_request.application_data),
            MessageRequest::Send(send_request) => (MessageType::Unary, send_request.subject_number, send_request.context.unwrap_or(0), &send_request.application_data),
            MessageRequest::Query(query_request) => (MessageType::Query, query_request.subject_number, query_request.context, &query_request.application_data),
            MessageRequest::Reply(reply_request) => (MessageType::Reply, reply_request.subject_number, reply_request.context, &reply_request.application_data),
            MessageRequest::Announce(announce_request) => (MessageType::Unary, announce_request.subject_number, announce_request.context.unwrap_or(0), &announce_request.application_data),
        };

        MessageParameters {
            message_type,
            priority: self.priority().unwrap_or(PRIORITY_DEFAULT),
            flow_label: self.flow_label().unwrap_or(FLOW_LABEL_DEFAULT),
            source_continuum_number,
            source_unit_number,
            source_module_number,
            context_number,
            subject_number,
            application_data: match application_data {
                Some(application_data) => application_data.as_ref(),
                None => &[],
            },
        }
    }
}

/// CCSDS 735.1-B-1 - 4.3.3 Remote AMS Private Message Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Envelope {
    subject_number: i16,
    length: u16,
}

/// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Recipient {
    destination: Destination,
    envelope: Option<Envelope>,
}

/// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MessageTransmission {
    Destination(Destination),
    Destinations { destination_index: usize },
    RemoteAms(EnvelopeDestination),
    EnvelopeDestinations { envelope: Envelope, destination_index: usize },
}

/// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
#[must_use]
pub struct ModuleOutputs<'m, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData = [u8; 0]>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
{
    module: &'m mut Module<'s, ManagementInformationBase, ModuleClock, Address>,
    fault_expression: Option<FaultExpression>,
    message_request: Option<MessageRequest<ApplicationData>>,
    message_transmission: Option<MessageTransmission>,
    query_time: Option<Duration>,
    module_error: Option<ModuleError<ManagementInformationBase::Error>>,
}

impl<'m, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData> ModuleOutputs<'m, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    Address: Clone + PartialEq,
    ApplicationData: AsRef<[u8]>,
{
    /// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
    fn new(module: &'m mut Module<'s, ManagementInformationBase, ModuleClock, Address>) -> Self {
        Self {
            module,
            fault_expression: None,
            message_request: None,
            message_transmission: None,
            query_time: None,
            module_error: None,
        }
    }

    /// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
    pub fn poll(&mut self) -> Result<Option<ModuleOutput<'_, Address>>, ModuleError<ManagementInformationBase::Error>> {
        if let Some(transmission) = self.module.outbox.take_transmission() {
            let transport_service_data_unit = self.module.outbox.message(transmission.start, transmission.end);

            return Ok(Some(ModuleOutput::MetaAmsTransportRequest(TransportRequest::new(transport_service_data_unit, transmission.address, FLOW_LABEL_DEFAULT))));
        }

        while let Some(meta_ams_indication) = self.module.outbox.take_indication() {
            let indication = match meta_ams_indication {
                MetaAmsIndication::RegisterIndication(register_indication) => Indication::RegisterIndication(register_indication),
                MetaAmsIndication::UnregisterIndication(unregister_indication) => Indication::UnregisterIndication(unregister_indication),
                MetaAmsIndication::AssertInvitationIndication(assert_invitation_indication) => Indication::AssertInvitationIndication(assert_invitation_indication),
                MetaAmsIndication::CancelInvitationIndication(cancel_invitation_indication) => Indication::CancelInvitationIndication(cancel_invitation_indication),
                MetaAmsIndication::AssertSubscriptionIndication(assert_subscription_indication) => Indication::AssertSubscriptionIndication(assert_subscription_indication),
                MetaAmsIndication::CancelSubscriptionIndication(cancel_subscription_indication) => Indication::CancelSubscriptionIndication(cancel_subscription_indication),
                MetaAmsIndication::FaultIndication(fault_indication) => Indication::FaultIndication(fault_indication),
                MetaAmsIndication::ModuleIsDeadIndication(module_is_dead_indication) => Indication::ModuleIsDeadIndication(module_is_dead_indication),
                MetaAmsIndication::CeaseOperations | MetaAmsIndication::RestartRegistrar { .. } => continue,
            };

            return Ok(Some(ModuleOutput::Indication(indication)));
        }

        let recipient = match self.next_recipient() {
            Ok(recipient) => recipient,
            Err(module_error) => {
                self.message_transmission = None;

                return Err(module_error);
            },
        };

        if let Some(fault_expression) = self.fault_expression.take() {
            return Ok(Some(ModuleOutput::Indication(Indication::FaultIndication(FaultIndication::new(fault_expression)))));
        }

        if let Some(recipient) = recipient {
            return self.transmit(&recipient);
        }

        if let Some(context) = self.next_timed_out_query() {
            return Ok(Some(ModuleOutput::Indication(Indication::FaultIndication(FaultIndication::new(FaultExpression::QueryTimedOut { context })))));
        }

        match self.module_error.take() {
            Some(module_error) => Err(module_error),
            None => Ok(None),
        }
    }

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    pub fn transmission_failed(&mut self) -> FaultIndication {
        FaultIndication::new(FaultExpression::TransmissionFailed)
    }

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    fn next_recipient(&mut self) -> Result<Option<Recipient>, ModuleError<ManagementInformationBase::Error>> {
        while let (Some(message_request), Some(message_transmission)) = (&self.message_request, self.message_transmission) {
            let (destination, envelope) = match message_transmission {
                MessageTransmission::Destination(destination) => {
                    self.message_transmission = None;

                    return Ok(Some(Recipient { destination, envelope: None }));
                },
                MessageTransmission::Destinations { destination_index } => {
                    let destination = match message_request {
                        MessageRequest::Publish(publish_request) => match self.module.publish_procedure.publish(&self.module.management_information_base, &self.module.module_state, publish_request) {
                            Ok(mut destinations) => Ok(destinations.nth(destination_index)),
                            Err(fault_expression) => Err(fault_expression),
                        },
                        MessageRequest::Announce(announce_request) => match self.module.announce_procedure.announce(&self.module.management_information_base, &self.module.module_state, announce_request) {
                            Ok(mut announcement) => Ok(announcement.destinations.nth(destination_index)),
                            Err(fault_expression) => Err(fault_expression),
                        },
                        _ => Ok(None),
                    };

                    self.message_transmission = match (&destination, message_request) {
                        (Ok(Some(_)), _) => Some(MessageTransmission::Destinations { destination_index: destination_index + 1 }),
                        (Ok(None), MessageRequest::Announce(announce_request)) if announce_request.continuum_number != self.module.management_information_base.local_continuum_number() => Some(MessageTransmission::RemoteAms(EnvelopeDestination {
                            control_code: ControlCode::AnnounceOnReception,
                            continuum_number: announce_request.continuum_number,
                            unit_number: announce_request.unit_number,
                            destination_identifier_number: announce_request.role_number,
                        })),
                        _ => None,
                    };

                    (destination, None)
                },
                MessageTransmission::RemoteAms(envelope_destination) => {
                    let message_parameters = message_request.message_parameters(self.module.management_information_base.local_continuum_number(), self.module.module_state.unit_number, self.module.module_state.module_number);

                    let enveloped_message = match self.module.remote_ams_private_message_transmission_procedure.envelop(&self.module.management_information_base, &message_parameters, &envelope_destination, self.module.module_state.role_number, &mut *self.module.envelope_buffer) {
                        Ok(enveloped_message) => enveloped_message,
                        Err(remote_ams_private_message_transmission_procedure_error) => return Err(ModuleError::RemoteAmsPrivateMessageTransmissionProcedureError(remote_ams_private_message_transmission_procedure_error)),
                    };

                    let length = match u16::try_from(enveloped_message.remote_ams_protocol_data_unit.buffer().len()) {
                        Ok(length) => length,
                        Err(_) => return Err(ModuleError::AsynchronousMessageServiceError(AsynchronousMessageServiceError::InvalidApplicationDataLength)),
                    };

                    let envelope = Envelope {
                        subject_number: enveloped_message.subject_number,
                        length,
                    };

                    self.message_transmission = Some(MessageTransmission::EnvelopeDestinations { envelope, destination_index: 0 });

                    continue;
                },
                MessageTransmission::EnvelopeDestinations { envelope, destination_index } => {
                    let publish_request = match PublishRequest::new(envelope.subject_number, message_request.priority(), message_request.flow_label(), envelope.length, Some(&self.module.envelope_buffer[..usize::from(envelope.length)]), None) {
                        Ok(publish_request) => publish_request,
                        Err(asynchronous_message_service_error) => return Err(ModuleError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
                    };

                    let destination = match self.module.publish_procedure.publish(&self.module.management_information_base, &self.module.module_state, &publish_request) {
                        Ok(mut destinations) => Ok(destinations.nth(destination_index)),
                        Err(fault_expression) => Err(fault_expression),
                    };

                    self.message_transmission = match destination {
                        Ok(Some(_)) => Some(MessageTransmission::EnvelopeDestinations {
                            envelope,
                            destination_index: destination_index + 1,
                        }),
                        _ => None,
                    };

                    (destination, Some(envelope))
                },
            };

            match destination {
                Ok(Some(destination)) => return Ok(Some(Recipient { destination, envelope })),
                Ok(None) => {},
                Err(fault_expression) => {
                    self.fault_expression = Some(fault_expression);

                    return Ok(None);
                },
            }
        }

        Ok(None)
    }

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    fn transmit(&mut self, recipient: &Recipient) -> Result<Option<ModuleOutput<'_, Address>>, ModuleError<ManagementInformationBase::Error>> {
        let message_request = match &self.message_request {
            Some(message_request) => message_request,
            None => return Ok(None),
        };

        let mut message_parameters = message_request.message_parameters(self.module.management_information_base.local_continuum_number(), self.module.module_state.unit_number, self.module.module_state.module_number);

        if let Some(envelope) = recipient.envelope {
            message_parameters = MessageParameters {
                message_type: MessageType::Unary,
                context_number: 0,
                subject_number: envelope.subject_number,
                application_data: &self.module.envelope_buffer[..usize::from(envelope.length)],
                ..message_parameters
            };
        }

        match self.module.message_transmission_procedure.transmit(&self.module.management_information_base, &self.module.module_state, &recipient.destination, &message_parameters, &mut *self.module.transmission_buffer) {
            Ok(transport_request) => Ok(Some(ModuleOutput::TransportRequest(transport_request))),
            Err(MessageTransmissionProcedureError::Fault(fault_expression)) => Ok(Some(ModuleOutput::Indication(Indication::FaultIndication(FaultIndication::new(fault_expression))))),
            Err(message_transmission_procedure_error) => {
                self.message_transmission = None;

                Err(ModuleError::MessageTransmissionProcedureError(message_transmission_procedure_error))
            },
        }
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    fn next_timed_out_query(&mut self) -> Option<u32> {
        let now = match self.query_time {
            Some(now) => now,
            None => return None,
        };

        self.module.module_state.pending_queries.iter_mut().find_map(|entry| match entry {
            Some(PendingQuery { context, deadline: Some(deadline) }) if *deadline <= now => {
                let context = *context;

                *entry = None;

                Some(context)
            },
            _ => None,
        })
    }
}

impl<'m, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData> Drop for ModuleOutputs<'m, 's, ManagementInformationBase, ModuleClock, Address, ApplicationData>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
{
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    fn drop(&mut self) {
        self.module.outbox.clear();
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::meta_ams_module_state::RegistrationState;
    use crate::function::module_state::ModuleStateError;
    use crate::function::module_state::NotedAssertion;
    use crate::function::test::BEST_EFFORT;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::RESTRICTED_SUBJECT_NUMBER;
    use crate::function::test::TestMessage;
    use crate::function::test::VENTURE_NUMBER;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnit;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::ROLE_NUMBER_REMOTE_AMS;
    use crate::service::asynchronous_message_service::announce_request::AnnounceRequest;
    use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
    use crate::service::asynchronous_message_service::publish_request::PublishRequest;
    use crate::service::asynchronous_message_service::query_request::QueryRequest;
    use crate::service::asynchronous_message_service::register_request::RegisterRequest;
    use crate::service::asynchronous_message_service::send_request::SendRequest;
    use crate::service::module::ModuleError;
    use crate::service::test::CONFIGURATION_SERVER_ADDRESS;
    use crate::service::test::ModuleRecorder;
    use crate::service::test::Pools;
    use crate::service::test::REGISTRAR_ADDRESS;
    use crate::service::transport_service::transport_indication::TransportIndication;

    #[test]
    fn publishes_to_each_subscriber() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_modules[1] = Some(noted_module(0, 3, 3));
        pools.noted_subscriptions[0] = Some(noted_assertion(2, 5));
        pools.noted_subscriptions[1] = Some(noted_assertion(3, 0));

        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let publish_request = PublishRequest::new(5, Some(2), None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(module_recorder.record(module.publish_request(publish_request)), Ok(()));
        assert_eq!(module_recorder.lower_layer.count, 2);
        assert_eq!(module_recorder.lower_layer.addresses[..2], [200, 300]);
        assert_eq!(module_recorder.lower_layer.flow_labels[..2], [6, 6]);
        assert_eq!(ApplicationAmsMessage::new(module_recorder.lower_layer.transport_service_data_unit(1)).unwrap().application_ams_message_header().priority(), 2);
    }

    #[test]
    fn delivers_faults() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_invitations[0] = Some(NotedAssertion { delivery_vector_number: 2, ..noted_assertion(2, 0) });

        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 3, 5, None, None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(module_recorder.record(module.send_request(send_request)), Ok(()));
        assert_eq!(module_recorder.user.faults[0], Some(FaultExpression::NoInvitation));

        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(module_recorder.record(module.send_request(send_request)), Ok(()));
        assert_eq!(module_recorder.user.faults[1], Some(FaultExpression::NoBestFitDeliveryPoint));
        assert_eq!(module_recorder.lower_layer.count, 0);
    }

    #[test]
    fn reports_failed_transmission() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_invitations[0] = Some(noted_assertion(2, 0));

        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None::<&[u8]>, None).unwrap();

        module_recorder.lower_layer.failing = true;

        assert_eq!(module_recorder.record(module.send_request(send_request)), Ok(()));
        assert_eq!(module_recorder.user.faults[0], Some(FaultExpression::TransmissionFailed));
    }

    #[test]
    fn sends_through_remote_ams_gateway() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, ROLE_NUMBER_REMOTE_AMS));
        pools.noted_subscriptions[0] = Some(noted_assertion(2, -2));

        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let send_request = SendRequest::new(2, 4, 5, 6, None, None, 1, Some(&[7]), None).unwrap();

        assert_eq!(module_recorder.record(module.send_request(send_request)), Ok(()));
        assert_eq!(module_recorder.lower_layer.count, 1);
        assert_eq!(module_recorder.lower_layer.addresses[0], 200);

        let application_ams_message = ApplicationAmsMessage::new(module_recorder.lower_layer.transport_service_data_unit(0)).unwrap();
        let remote_ams_protocol_data_unit = RemoteAmsProtocolDataUnit::new(application_ams_message.application_data().unwrap()).unwrap();

        assert_eq!(application_ams_message.application_ams_message_header().message_subject_number(), -2);
        assert_eq!(remote_ams_protocol_data_unit.validate(), Ok(()));
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().control_code(), ControlCode::SendOnReception);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().unit_number(), 4);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().destination_identifier_number(), 5);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().source_identifier_number(), 3);
    }

    #[test]
    fn announces_to_inviting_modules_and_remote_continua() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_modules[1] = Some(noted_module(0, 3, ROLE_NUMBER_REMOTE_AMS));
        pools.noted_invitations[0] = Some(noted_assertion(2, 0));
        pools.noted_subscriptions[0] = Some(noted_assertion(3, -1));

        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let announce_request = AnnounceRequest::new(0, 0, 3, 5, None, None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(module_recorder.record(module.announce_request(announce_request)), Ok(()));
        assert_eq!(module_recorder.lower_layer.count, 2);
        assert_eq!(module_recorder.lower_layer.addresses[..2], [200, 300]);
    }

    #[test]
    fn times_out_queries() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_invitations[0] = Some(noted_assertion(2, 0));

        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let query_request = QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None::<&[u8]>, Some(Duration::from_secs(5)), 7).unwrap();

        assert_eq!(module_recorder.record(module.query_request(query_request)), Ok(()));
        assert_eq!(module_recorder.record(module.query_request(query_request)), Ok(()));
        assert_eq!(module_recorder.user.faults[0], Some(FaultExpression::DuplicateContext));

        module.clock.now = Duration::from_secs(4);

        assert_eq!(module_recorder.record(module.expire_timers()), Ok(()));
        assert_eq!(module_recorder.user.fault_count, 1);

        module.clock.now = Duration::from_secs(5);

        assert_eq!(module_recorder.record(module.expire_timers()), Ok(()));
        assert_eq!(module_recorder.user.faults[1], Some(FaultExpression::QueryTimedOut { context: 7 }));
        assert!(!module.module_state.is_pending_query(7));
    }

    #[test]
    fn discards_ill_formed_messages() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let transport_indication = TransportIndication::new(&[0u8; 8], 100u32, 0);

        assert_eq!(module_recorder.record_indication(module.transport_indication(transport_indication)), Ok(()));
        assert_eq!(module_recorder.user.fault_count, 0);
        assert_eq!(module_recorder.user.message_count, 0);
    }

    #[test]
    fn interrogates_configuration_servers_to_locate_registrar() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, None, None).unwrap();

        assert_eq!(module_recorder.record(module.register_request(register_request)), Ok(()));
        assert_eq!(module.meta_ams_module_state.registration_state, RegistrationState::LocatingRegistrar);
        assert_eq!(module_recorder.meta_ams_lower_layer.count(), 1);
        assert_eq!(module_recorder.meta_ams_lower_layer.message(0).destination, CONFIGURATION_SERVER_ADDRESS);
        assert_eq!(module_recorder.meta_ams_lower_layer.message(0).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::RegistrarQuery);

        module.clock.now = Duration::from_secs(5);

        assert_eq!(module_recorder.record(module.expire_timers()), Ok(()));
        assert_eq!(module_recorder.meta_ams_lower_layer.count(), 2);
        assert_eq!(module_recorder.meta_ams_lower_layer.message(1).destination, 11);

        let registrar_unknown = TestMessage::new(MetaAmsProtocolDataUnitType::RegistrarUnknown, 0, 0, 0, 1, &[]);
        let transport_indication = TransportIndication::new(&registrar_unknown.buffer[..registrar_unknown.length], 11, 0);

        assert_eq!(module_recorder.record(module.meta_ams_transport_indication(transport_indication)), Ok(()));
        assert_eq!(module.meta_ams_module_state.registration_state, RegistrationState::Unregistered);
        assert_eq!(module_recorder.user.faults[0], Some(FaultExpression::RegistrarLocationFailed));
    }

    #[test]
    fn times_out_registration() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, None, None).unwrap();

        module.meta_ams_module_state.registrar_address = Some(REGISTRAR_ADDRESS);

        assert_eq!(module_recorder.record(module.register_request(register_request)), Ok(()));
        assert_eq!(module_recorder.meta_ams_lower_layer.message(0).destination, REGISTRAR_ADDRESS);
        assert_eq!(module_recorder.meta_ams_lower_layer.message(0).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::ModuleRegistration);

        module.clock.now = Duration::from_secs(4);

        assert_eq!(module_recorder.record(module.expire_timers()), Ok(()));
        assert_eq!(module_recorder.user.fault_count, 0);

        module.clock.now = Duration::from_secs(5);

        assert_eq!(module_recorder.record(module.expire_timers()), Ok(()));
        assert_eq!(module_recorder.user.faults[0], Some(FaultExpression::RegistrationTimedOut));
        assert_eq!(module.meta_ams_module_state.registration_state, RegistrationState::Unregistered);
    }

    #[test]
    fn stops_when_declared_dead() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let you_are_dead = TestMessage::new(MetaAmsProtocolDataUnitType::YouAreDead, VENTURE_NUMBER, 0, 0, 0, &[]);
        let transport_indication = TransportIndication::new(&you_are_dead.buffer[..you_are_dead.length], REGISTRAR_ADDRESS, 0);
        let assert_subscription_request = AssertSubscriptionRequest::new(5, BEST_EFFORT, None, None, 0, 0, 0).unwrap();

        module.meta_ams_module_state.registrar_address = Some(REGISTRAR_ADDRESS);
        module.meta_ams_module_state.registration_state = RegistrationState::Registered;

        assert_eq!(module_recorder.record(module.meta_ams_transport_indication(transport_indication)), Ok(()));
        assert_eq!(module.meta_ams_module_state.registration_state, RegistrationState::Stopped);
        assert_eq!(module_recorder.user.module_is_dead_count, 1);
        assert_eq!(module_recorder.record(module.assert_subscription_request(assert_subscription_request)), Ok(()));
        assert_eq!(module_recorder.record(module.meta_ams_transport_indication(transport_indication)), Ok(()));
        assert_eq!(module_recorder.record(module.expire_timers()), Ok(()));
        assert_eq!(module_recorder.meta_ams_lower_layer.count(), 0);
        assert_eq!(module_recorder.user.module_is_dead_count, 1);
        assert_eq!(module_recorder.user.assert_subscription_count, 0);
    }

    #[test]
    fn reports_failed_meta_ams_transmission() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, None, None).unwrap();

        module_recorder.meta_ams_lower_layer.failing = true;

        assert_eq!(module_recorder.record(module.register_request(register_request)), Ok(()));
        assert_eq!(module_recorder.user.faults[0], Some(FaultExpression::TransmissionFailed));
    }

    #[test]
    fn discards_outputs_when_dropped() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, None, None).unwrap();

        drop(module.register_request(register_request));

        assert_eq!(module.outbox.length, 0);
        assert!(module.outbox.transmissions.iter().all(|transmission| transmission.is_none()));
        assert!(matches!(module.expire_timers().poll(), Ok(None)));
    }

    #[test]
    fn reports_full_pending_query_pool() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_invitations[0] = Some(noted_assertion(2, 0));

        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);

        for context in 1..=2 {
            let query_request = QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None::<&[u8]>, None, context).unwrap();

            assert_eq!(module_recorder.record(module.query_request(query_request)), Ok(()));
        }

        let query_request = QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None::<&[u8]>, None, 3).unwrap();

        assert_eq!(module_recorder.record(module.query_request(query_request)), Err(ModuleError::ModuleStateError(ModuleStateError::PoolFull)));
        assert_eq!(module_recorder.lower_layer.count, 2);
    }

    #[test]
    fn rejects_unauthorized_publish_and_announce_requests() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);

        module.module_state.role_number = 2;

        let publish_request = PublishRequest::new(RESTRICTED_SUBJECT_NUMBER, None, None, 0, None::<&[u8]>, None).unwrap();
        let announce_request = AnnounceRequest::new(0, 0, 0, RESTRICTED_SUBJECT_NUMBER, None, None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(module_recorder.record(module.publish_request(publish_request)), Ok(()));
        assert_eq!(module_recorder.record(module.announce_request(announce_request)), Ok(()));
        assert_eq!(module_recorder.user.faults[..2], [Some(FaultExpression::NotAuthorizedSender); 2]);
        assert_eq!(module_recorder.user.fault_count, 2);
        assert_eq!(module_recorder.lower_layer.count, 0);
    }

    #[test]
    fn reports_next_expiration() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_invitations[0] = Some(noted_assertion(2, 0));

        let mut module = pools.module(1, false);
        let mut module_recorder = ModuleRecorder::new(1);
        let query_request = QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None::<&[u8]>, Some(Duration::from_secs(5)), 7).unwrap();

        assert_eq!(module.next_expiration(), None);
        assert_eq!(module_recorder.record(module.query_request(query_request)), Ok(()));
        assert_eq!(module.next_expiration(), Some(Duration::from_secs(5)));

        module.meta_ams_module_state.registration_state = RegistrationState::Registering { query_number: 1, deadline: Duration::from_secs(3) };

        assert_eq!(module.next_expiration(), Some(Duration::from_secs(3)));

        module.meta_ams_module_state.registration_state = RegistrationState::Stopped;

        assert_eq!(module.next_expiration(), None);
    }
}
