pub use crate::function::announce_procedure::announce_procedure::AnnounceProcedure;
pub use crate::function::message_transmission_procedure::message_transmission_procedure::MessageTransmissionProcedure;
pub use crate::function::module_state::module_state::ModuleState;
pub use crate::function::publish_procedure::publish_procedure::PublishProcedure;
pub use crate::function::query_procedure::query_procedure::QueryProcedure;
pub use crate::function::receive_procedure::receive_procedure::ReceiveProcedure;
pub use crate::function::remote_ams_private_message_transmission_procedure::remote_ams_private_message_transmission_procedure::RemoteAmsPrivateMessageTransmissionProcedure;
pub use crate::function::reply_procedure::reply_procedure::ReplyProcedure;
pub use crate::function::send_procedure::send_procedure::SendProcedure;
pub use crate::service::module::Clock;
pub use crate::service::module::ModuleError;
pub use crate::function::MetaAmsConfiguration;
pub use crate::function::Outbox;
pub use crate::function::configuration_server_interrogation_procedure::configuration_server_interrogation_procedure::ConfigurationServerInterrogationProcedure;
pub use crate::function::heartbeat_procedure::heartbeat_procedure::HeartbeatProcedure;
pub use crate::function::invitation_assertion_procedure::invitation_assertion_procedure::InvitationAssertionProcedure;
pub use crate::function::invitation_cancellation_procedure::invitation_cancellation_procedure::InvitationCancellationProcedure;
pub use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
pub use crate::function::module_registration_procedure::module_registration_procedure::ModuleRegistrationProcedure;
pub use crate::function::reconnection_procedure::reconnection_procedure::ReconnectionProcedure;
pub use crate::function::registrar_location_procedure::registrar_location_procedure::RegistrarLocationProcedure;
pub use crate::function::resynchronization_procedure::resynchronization_procedure::ResynchronizationProcedure;
pub use crate::function::subscription_assertion_procedure::subscription_assertion_procedure::SubscriptionAssertionProcedure;
pub use crate::function::subscription_cancellation_procedure::subscription_cancellation_procedure::SubscriptionCancellationProcedure;
pub use crate::function::unregistration_procedure::unregistration_procedure::UnregistrationProcedure;

use core::time::Duration;

use ccsds_io_rs::sender::Sender;

use crate::function::Destination;
use crate::function::MetaAmsIndication;
use crate::function::MetaAmsMessage;
use crate::function::MetaAmsProcedureError;
use crate::function::heartbeat_procedure::heartbeat_procedure::HeartbeatOutcome;
use crate::function::meta_ams_module_state::RegistrationState;
use crate::function::receive_meta_ams_protocol_data_unit;
use crate::function::registrar_location_procedure::registrar_location_procedure::RegistrarLocation;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::service::asynchronous_message_service::assert_invitation_indication::AssertInvitationIndication;
use crate::service::asynchronous_message_service::assert_invitation_request::AssertInvitationRequest;
use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;
use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
use crate::service::asynchronous_message_service::cancel_invitation_indication::CancelInvitationIndication;
use crate::service::asynchronous_message_service::cancel_invitation_request::CancelInvitationRequest;
use crate::service::asynchronous_message_service::cancel_subscription_indication::CancelSubscriptionIndication;
use crate::service::asynchronous_message_service::cancel_subscription_request::CancelSubscriptionRequest;
use crate::service::asynchronous_message_service::module_is_dead_indication::ModuleIsDeadIndication;
use crate::service::asynchronous_message_service::register_indication::RegisterIndication;
use crate::service::asynchronous_message_service::register_request::RegisterRequest;
use crate::service::asynchronous_message_service::unregister_indication::UnregisterIndication;
use crate::service::asynchronous_message_service::unregister_request::UnregisterRequest;
use crate::function::MessageParameters;
use crate::function::PrivateMessageTransmission;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::message_transmission_procedure::MessageTransmissionProcedureError;
use crate::function::module_state::PendingQuery;
use crate::function::receive_procedure::ReceiveProcedureError;
use crate::function::receive_procedure::receive_procedure::Reception;
use crate::function::remote_ams_private_message_transmission_procedure::remote_ams_private_message_transmission_procedure::EnvelopeDestination;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
use crate::service::asynchronous_message_service::FLOW_LABEL_DEFAULT;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::PRIORITY_DEFAULT;
use crate::service::asynchronous_message_service::announce_request::AnnounceRequest;
use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
use crate::service::asynchronous_message_service::message_indication::MessageIndication;
use crate::service::asynchronous_message_service::publish_request::PublishRequest;
use crate::service::asynchronous_message_service::query_indication::QueryIndication;
use crate::service::asynchronous_message_service::query_request::QueryRequest;
use crate::service::asynchronous_message_service::reply_indication::ReplyIndication;
use crate::service::asynchronous_message_service::reply_request::ReplyRequest;
use crate::service::asynchronous_message_service::send_request::SendRequest;
use crate::service::transport_service::TransportIndication;
use crate::service::transport_service::TransportRequest;

/// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
pub struct Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User> {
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
    pub lower_layer: LowerLayer,
    pub meta_ams_lower_layer: MetaAmsLowerLayer,
    pub user: User,
    pub transmission_buffer: &'s mut [u8],
    pub envelope_buffer: &'s mut [u8],
    pub reception_buffer: &'s mut [u8],
}

impl<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User> Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User> {
    /// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
    #[allow(clippy::too_many_arguments)]
    pub fn new(management_information_base: ManagementInformationBase, clock: ModuleClock, module_state: ModuleState<'s, Address>, meta_ams_module_state: MetaAmsModuleState<'s, Address>, meta_ams_configuration: MetaAmsConfiguration<'s>, lower_layer: LowerLayer, meta_ams_lower_layer: MetaAmsLowerLayer, user: User, outbox: Outbox<'s, Address>, transmission_buffer: &'s mut [u8], envelope_buffer: &'s mut [u8], reception_buffer: &'s mut [u8]) -> Self {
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
            lower_layer,
            meta_ams_lower_layer,
            user,
            transmission_buffer,
            envelope_buffer,
            reception_buffer,
        }
    }
}

impl<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    /// CCSDS 735.1-B-1 - 4.3.8 Receive
    pub async fn transport_indication(&mut self, transport_indication: &TransportIndication<'_, Address>) -> Result<(), ModuleError<ManagementInformationBase::Error, UserError>> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return Ok(());
        }

        let reception = self.receive_procedure.receive(&self.management_information_base, &mut self.module_state, transport_indication.transport_service_data_unit, &mut *self.reception_buffer);

        let user_result = match reception {
            Ok(Reception::MessageIndication(message_indication)) => self.user.send(&message_indication).await,
            Ok(Reception::QueryIndication(query_indication)) => self.user.send(&query_indication).await,
            Ok(Reception::ReplyIndication(reply_indication)) => self.user.send(&reply_indication).await,
            Err(ReceiveProcedureError::Fault(fault_expression)) => self.user.send(&FaultIndication::new(fault_expression)).await,
            Err(ReceiveProcedureError::ApplicationAmsMessageError(_)) => return Ok(()),
            Err(receive_procedure_error) => return Err(ModuleError::ReceiveProcedureError(receive_procedure_error)),
        };

        match user_result {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ModuleError::UserError(user_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    pub async fn poll(&mut self) -> Result<(), ModuleError<ManagementInformationBase::Error, UserError>> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return Ok(());
        }

        let now = self.clock.now();
        let result = self.poll_meta_ams(now);

        if let Err(module_error) = self.conclude(result).await {
            return Err(module_error);
        }

        for index in 0..self.module_state.pending_queries.len() {
            let expired = match &self.module_state.pending_queries[index] {
                Some(PendingQuery { deadline: Some(deadline), .. }) => *deadline <= now,
                _ => false,
            };

            if expired
                && let Some(pending_query) = self.module_state.pending_queries[index].take()
                && let Err(module_error) = Self::deliver_fault(&mut self.user, FaultExpression::QueryTimedOut { context: pending_query.context }).await
            {
                return Err(module_error);
            }
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub async fn meta_ams_transport_indication(&mut self, transport_indication: &TransportIndication<'_, Address>) -> Result<(), ModuleError<ManagementInformationBase::Error, UserError>> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return Ok(());
        }

        let meta_ams_message = match receive_meta_ams_protocol_data_unit(&self.management_information_base, transport_indication.transport_service_data_unit) {
            Ok(meta_ams_message) => meta_ams_message,
            Err(_) => return Ok(()),
        };

        let now = self.clock.now();
        let result = self.receive_meta_ams_message(&meta_ams_message, transport_indication.source_transport_service_address.clone(), now);

        self.conclude(result).await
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
    fn poll_meta_ams(&mut self, now: Duration) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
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
    async fn conclude(&mut self, result: Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>>) -> Result<(), ModuleError<ManagementInformationBase::Error, UserError>> {
        match result {
            Ok(()) => self.flush().await,
            Err(MetaAmsProcedureError::SupplementaryDataError(_) | MetaAmsProcedureError::InvalidSupplementaryDataLength | MetaAmsProcedureError::InvalidMetaAmsEndpointName) => {
                self.outbox.clear();

                Ok(())
            },
            Err(meta_ams_procedure_error) => {
                self.outbox.clear();

                Err(ModuleError::MetaAmsProcedureError(meta_ams_procedure_error))
            },
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    async fn flush(&mut self) -> Result<(), ModuleError<ManagementInformationBase::Error, UserError>> {
        for index in 0..self.outbox.transmissions.len() {
            let transmission = match &self.outbox.transmissions[index] {
                Some(transmission) => transmission,
                None => continue,
            };

            let transport_request = TransportRequest {
                transport_service_data_unit: self.outbox.message(transmission.start, transmission.end),
                destination_transport_service_address: transmission.address.clone(),
                flow_label: FLOW_LABEL_DEFAULT,
            };

            if self.meta_ams_lower_layer.send(&transport_request).await.is_err()
                && let Err(module_error) = Self::deliver_fault(&mut self.user, FaultExpression::TransmissionFailed).await
            {
                self.outbox.clear();

                return Err(module_error);
            }
        }

        for index in 0..self.outbox.indications.len() {
            let user_result = match self.outbox.indications[index] {
                Some(MetaAmsIndication::RegisterIndication(register_indication)) => self.user.send(&register_indication).await,
                Some(MetaAmsIndication::UnregisterIndication(unregister_indication)) => self.user.send(&unregister_indication).await,
                Some(MetaAmsIndication::AssertSubscriptionIndication(assert_subscription_indication)) => self.user.send(&assert_subscription_indication).await,
                Some(MetaAmsIndication::CancelSubscriptionIndication(cancel_subscription_indication)) => self.user.send(&cancel_subscription_indication).await,
                Some(MetaAmsIndication::AssertInvitationIndication(assert_invitation_indication)) => self.user.send(&assert_invitation_indication).await,
                Some(MetaAmsIndication::CancelInvitationIndication(cancel_invitation_indication)) => self.user.send(&cancel_invitation_indication).await,
                Some(MetaAmsIndication::FaultIndication(fault_indication)) => self.user.send(&fault_indication).await,
                Some(MetaAmsIndication::ModuleIsDeadIndication(module_is_dead_indication)) => self.user.send(&module_is_dead_indication).await,
                Some(MetaAmsIndication::CeaseOperations | MetaAmsIndication::RestartRegistrar { .. }) | None => Ok(()),
            };

            if let Err(user_error) = user_result {
                self.outbox.clear();

                return Err(ModuleError::UserError(user_error));
            }
        }

        self.outbox.clear();

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 3.1.17 FAULT.INDICATION
    async fn deliver_fault(user: &mut User, fault_expression: FaultExpression) -> Result<(), ModuleError<ManagementInformationBase::Error, UserError>> {
        match user.send(&FaultIndication::new(fault_expression)).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ModuleError::UserError(user_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    fn message_parameters<'a>(&self, message_type: MessageType, subject_number: i16, priority: Option<u8>, flow_label: Option<u8>, context_number: u32, application_data: Option<&'a [u8]>) -> MessageParameters<'a> {
        MessageParameters {
            message_type,
            priority: priority.unwrap_or(PRIORITY_DEFAULT),
            flow_label: flow_label.unwrap_or(FLOW_LABEL_DEFAULT),
            source_continuum_number: self.management_information_base.local_continuum_number(),
            source_unit_number: self.module_state.unit_number,
            source_module_number: self.module_state.module_number,
            context_number,
            subject_number,
            application_data: application_data.unwrap_or(&[]),
        }
    }

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    async fn transmit(&mut self, destination: &Destination, message_parameters: &MessageParameters<'_>) -> Result<(), ModuleError<ManagementInformationBase::Error, UserError>> {
        match self.message_transmission_procedure.transmit(&self.management_information_base, &self.module_state, destination, message_parameters, &mut *self.transmission_buffer) {
            Ok(transport_request) => match self.lower_layer.send(&transport_request).await {
                Ok(()) => Ok(()),
                Err(_) => Self::deliver_fault(&mut self.user, FaultExpression::TransmissionFailed).await,
            },
            Err(MessageTransmissionProcedureError::Fault(fault_expression)) => Self::deliver_fault(&mut self.user, fault_expression).await,
            Err(message_transmission_procedure_error) => Err(ModuleError::MessageTransmissionProcedureError(message_transmission_procedure_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 4.3.2 Publish
    async fn publish(&mut self, publish_request: &PublishRequest<'_>) -> Result<(), ModuleError<ManagementInformationBase::Error, UserError>> {
        let message_parameters = self.message_parameters(MessageType::Unary, publish_request.subject_number, publish_request.priority, publish_request.flow_label, publish_request.context.unwrap_or(0), publish_request.application_data);

        let mut destination_index = 0;

        loop {
            let destination = match self.publish_procedure.publish(&self.management_information_base, &self.module_state, publish_request) {
                Ok(mut destinations) => destinations.nth(destination_index),
                Err(fault_expression) => return Self::deliver_fault(&mut self.user, fault_expression).await,
            };

            let destination = match destination {
                Some(destination) => destination,
                None => return Ok(()),
            };

            if let Err(module_error) = self.transmit(&destination, &message_parameters).await {
                return Err(module_error);
            }

            destination_index += 1;
        }
    }

    /// CCSDS 735.1-B-1 - 4.3.3 Remote AMS Private Message Transmission
    async fn transmit_through_remote_ams(&mut self, message_parameters: &MessageParameters<'_>, envelope_destination: &EnvelopeDestination, priority: Option<u8>, flow_label: Option<u8>) -> Result<(), ModuleError<ManagementInformationBase::Error, UserError>> {
        let envelope_buffer = core::mem::take(&mut self.envelope_buffer);

        let result = match self.remote_ams_private_message_transmission_procedure.envelop(&self.management_information_base, message_parameters, envelope_destination, self.module_state.role_number, &mut *envelope_buffer) {
            Ok(enveloped_message) => {
                let envelope = enveloped_message.remote_ams_protocol_data_unit.buffer;

                match u16::try_from(envelope.len()) {
                    Ok(application_data_length) => match PublishRequest::new(enveloped_message.subject_number, priority, flow_label, application_data_length, Some(envelope), None) {
                        Ok(publish_request) => self.publish(&publish_request).await,
                        Err(asynchronous_message_service_error) => Err(ModuleError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
                    },
                    Err(_) => Err(ModuleError::AsynchronousMessageServiceError(AsynchronousMessageServiceError::InvalidApplicationDataLength)),
                }
            },
            Err(remote_ams_private_message_transmission_procedure_error) => Err(ModuleError::RemoteAmsPrivateMessageTransmissionProcedureError(remote_ams_private_message_transmission_procedure_error)),
        };

        self.envelope_buffer = envelope_buffer;

        result
    }

    /// CCSDS 735.1-B-1 - 4.3.4 Send
    #[allow(clippy::too_many_arguments)]
    async fn transmit_privately(&mut self, private_message_transmission: Result<PrivateMessageTransmission, FaultExpression>, message_parameters: &MessageParameters<'_>, continuum_number: u16, unit_number: u16, module_number: u8, priority: Option<u8>, flow_label: Option<u8>) -> Result<(), ModuleError<ManagementInformationBase::Error, UserError>> {
        match private_message_transmission {
            Ok(PrivateMessageTransmission::Local(destination)) => self.transmit(&destination, message_parameters).await,
            Ok(PrivateMessageTransmission::RemoteAms) => {
                let envelope_destination = EnvelopeDestination {
                    control_code: ControlCode::SendOnReception,
                    continuum_number,
                    unit_number,
                    destination_identifier_number: module_number,
                };

                self.transmit_through_remote_ams(message_parameters, &envelope_destination, priority, flow_label).await
            },
            Err(fault_expression) => Self::deliver_fault(&mut self.user, fault_expression).await,
        }
    }
}

impl<'s, 'r, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Sender<PublishRequest<'r>> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.3.2 Publish
    async fn send(&mut self, publish_request: &PublishRequest<'r>) -> Result<(), Self::Error> {
        self.publish(publish_request).await
    }
}

impl<'s, 'r, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Sender<SendRequest<'r>> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.3.4 Send
    async fn send(&mut self, send_request: &SendRequest<'r>) -> Result<(), Self::Error> {
        let private_message_transmission = self.send_procedure.send(&self.management_information_base, &self.module_state, send_request);
        let message_parameters = self.message_parameters(MessageType::Unary, send_request.subject_number, send_request.priority, send_request.flow_label, send_request.context.unwrap_or(0), send_request.application_data);

        self.transmit_privately(private_message_transmission, &message_parameters, send_request.continuum_number_of_destination, send_request.unit_number_of_destination, send_request.module_number_of_destination, send_request.priority, send_request.flow_label).await
    }
}

impl<'s, 'r, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Sender<QueryRequest<'r>> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    async fn send(&mut self, query_request: &QueryRequest<'r>) -> Result<(), Self::Error> {
        let private_message_transmission = self.query_procedure.query(&self.management_information_base, &self.module_state, query_request);

        if private_message_transmission.is_ok() {
            let deadline = match query_request.term {
                Some(term) if !term.is_zero() => Some(self.clock.now() + term),
                _ => None,
            };

            if let Err(module_state_error) = self.module_state.note_pending_query(PendingQuery { context: query_request.context, deadline }) {
                return Err(ModuleError::ModuleStateError(module_state_error));
            }
        }

        let message_parameters = self.message_parameters(MessageType::Query, query_request.subject_number, query_request.priority, query_request.flow_label, query_request.context, query_request.application_data);

        self.transmit_privately(private_message_transmission, &message_parameters, query_request.continuum_number_of_destination, query_request.unit_number_of_destination, query_request.module_number_of_destination, query_request.priority, query_request.flow_label).await
    }
}

impl<'s, 'r, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Sender<ReplyRequest<'r>> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.3.6 Reply
    async fn send(&mut self, reply_request: &ReplyRequest<'r>) -> Result<(), Self::Error> {
        let private_message_transmission = self.reply_procedure.reply(&self.management_information_base, &self.module_state, reply_request);
        let message_parameters = self.message_parameters(MessageType::Reply, reply_request.subject_number, reply_request.priority, reply_request.flow_label, reply_request.context, reply_request.application_data);

        self.transmit_privately(private_message_transmission, &message_parameters, reply_request.continuum_number_of_destination, reply_request.unit_number_of_destination, reply_request.module_number_of_destination, reply_request.priority, reply_request.flow_label).await
    }
}

impl<'s, 'r, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Sender<AnnounceRequest<'r>> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.3.7 Announce
    async fn send(&mut self, announce_request: &AnnounceRequest<'r>) -> Result<(), Self::Error> {
        let message_parameters = self.message_parameters(MessageType::Unary, announce_request.subject_number, announce_request.priority, announce_request.flow_label, announce_request.context.unwrap_or(0), announce_request.application_data);

        let remote_ams = match self.announce_procedure.announce(&self.management_information_base, &self.module_state, announce_request) {
            Ok(announcement) => announcement.remote_ams,
            Err(fault_expression) => return Self::deliver_fault(&mut self.user, fault_expression).await,
        };

        let mut destination_index = 0;

        loop {
            let destination = match self.announce_procedure.announce(&self.management_information_base, &self.module_state, announce_request) {
                Ok(mut announcement) => announcement.destinations.nth(destination_index),
                Err(fault_expression) => return Self::deliver_fault(&mut self.user, fault_expression).await,
            };

            let destination = match destination {
                Some(destination) => destination,
                None => break,
            };

            if let Err(module_error) = self.transmit(&destination, &message_parameters).await {
                return Err(module_error);
            }

            destination_index += 1;
        }

        if remote_ams {
            let envelope_destination = EnvelopeDestination {
                control_code: ControlCode::AnnounceOnReception,
                continuum_number: announce_request.continuum_number,
                unit_number: announce_request.unit_number,
                destination_identifier_number: announce_request.role_number,
            };

            return self.transmit_through_remote_ams(&message_parameters, &envelope_destination, announce_request.priority, announce_request.flow_label).await;
        }

        Ok(())
    }
}

impl<'s, 'r, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Sender<RegisterRequest<'r>> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.2.5 Module Registration
    async fn send(&mut self, register_request: &RegisterRequest<'r>) -> Result<(), Self::Error> {
        let now = self.clock.now();

        let result = match self.module_registration_procedure.register(&self.management_information_base, &mut self.meta_ams_module_state, &mut self.module_state, register_request, &mut self.outbox) {
            Ok(true) if self.meta_ams_module_state.registrar_address.is_some() => self.module_registration_procedure.request_registration(&self.management_information_base, &mut self.meta_ams_module_state, &self.module_state, now, &mut self.outbox),
            Ok(true) => self.locate_registrar(now),
            Ok(false) => Ok(()),
            Err(meta_ams_procedure_error) => Err(meta_ams_procedure_error),
        };

        self.conclude(result).await
    }
}

impl<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Sender<UnregisterRequest> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.2.6 Unregistration
    async fn send(&mut self, _unregister_request: &UnregisterRequest) -> Result<(), Self::Error> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return Ok(());
        }

        let now = self.clock.now();
        let result = self.unregistration_procedure.unregister(&self.management_information_base, &mut self.meta_ams_module_state, &self.module_state, now, &mut self.outbox);

        self.conclude(result).await
    }
}

impl<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Sender<AssertSubscriptionRequest> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.2.10 Subscription Assertion
    async fn send(&mut self, assert_subscription_request: &AssertSubscriptionRequest) -> Result<(), Self::Error> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return Ok(());
        }

        let now = self.clock.now();
        let result = self.subscription_assertion_procedure.assert_subscription(&self.management_information_base, &self.meta_ams_module_state, &mut self.module_state, assert_subscription_request, now, &mut self.outbox);

        self.conclude(result).await
    }
}

impl<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Sender<CancelSubscriptionRequest> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.2.11 Subscription Cancellation
    async fn send(&mut self, cancel_subscription_request: &CancelSubscriptionRequest) -> Result<(), Self::Error> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return Ok(());
        }

        let now = self.clock.now();
        let result = self.subscription_cancellation_procedure.cancel(&self.management_information_base, &self.meta_ams_module_state, &mut self.module_state, cancel_subscription_request, now, &mut self.outbox);

        self.conclude(result).await
    }
}

impl<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Sender<AssertInvitationRequest> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.2.12 Invitation Assertion
    async fn send(&mut self, assert_invitation_request: &AssertInvitationRequest) -> Result<(), Self::Error> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return Ok(());
        }

        let now = self.clock.now();
        let result = self.invitation_assertion_procedure.assert_invitation(&self.management_information_base, &self.meta_ams_module_state, &mut self.module_state, assert_invitation_request, now, &mut self.outbox);

        self.conclude(result).await
    }
}

impl<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User, UserError> Sender<CancelInvitationRequest> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, MetaAmsLowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase<Address = Address>,
    ModuleClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    MetaAmsLowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError> + Sender<RegisterIndication, Error = UserError> + Sender<UnregisterIndication, Error = UserError> + Sender<AssertSubscriptionIndication, Error = UserError> + Sender<CancelSubscriptionIndication, Error = UserError> + Sender<AssertInvitationIndication, Error = UserError> + Sender<CancelInvitationIndication, Error = UserError> + Sender<ModuleIsDeadIndication, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.2.13 Invitation Cancellation
    async fn send(&mut self, cancel_invitation_request: &CancelInvitationRequest) -> Result<(), Self::Error> {
        if self.meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return Ok(());
        }

        let now = self.clock.now();
        let result = self.invitation_cancellation_procedure.cancel(&self.management_information_base, &self.meta_ams_module_state, &mut self.module_state, cancel_invitation_request, now, &mut self.outbox);

        self.conclude(result).await
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use ccsds_io_rs::sender::Sender;

    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::function::module_state::NotedAssertion;
    use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnit;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::ROLE_NUMBER_REMOTE_AMS;
    use crate::service::asynchronous_message_service::announce_request::AnnounceRequest;
    use crate::service::asynchronous_message_service::publish_request::PublishRequest;
    use crate::service::asynchronous_message_service::query_request::QueryRequest;
    use crate::service::asynchronous_message_service::send_request::SendRequest;
    use crate::service::test::Pools;
    use crate::service::test::block_on;
    use crate::service::transport_service::TransportIndication;
    use crate::function::meta_ams_module_state::RegistrationState;
    use crate::function::test::TestMessage;
    use crate::function::test::VENTURE_NUMBER;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
    use crate::service::asynchronous_message_service::register_request::RegisterRequest;
    use crate::service::test::CONFIGURATION_SERVER_ADDRESS;
    use crate::service::test::REGISTRAR_ADDRESS;
    use crate::function::test::BEST_EFFORT;

    #[test]
    fn publishes_to_each_subscriber() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_modules[1] = Some(noted_module(0, 3, 3));
        pools.noted_subscriptions[0] = Some(noted_assertion(2, 5));
        pools.noted_subscriptions[1] = Some(noted_assertion(3, 0));

        let mut module = pools.module(1, false);
        let publish_request = PublishRequest::new(5, Some(2), None, 0, None, None).unwrap();

        assert_eq!(block_on(module.send(&publish_request)), Ok(()));
        assert_eq!(module.lower_layer.count, 2);
        assert_eq!(module.lower_layer.addresses[..2], [200, 300]);
        assert_eq!(module.lower_layer.flow_labels[..2], [6, 6]);
        assert_eq!(ApplicationAmsMessage::new(module.lower_layer.transport_service_data_unit(1)).unwrap().application_ams_message_header().priority(), 2);
    }

    #[test]
    fn delivers_faults() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_invitations[0] = Some(NotedAssertion { delivery_vector_number: 2, ..noted_assertion(2, 0) });

        let mut module = pools.module(1, false);
        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 3, 5, None, None, 0, None, None).unwrap();

        assert_eq!(block_on(module.send(&send_request)), Ok(()));
        assert_eq!(module.user.faults[0], Some(FaultExpression::NoInvitation));

        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None, None).unwrap();

        assert_eq!(block_on(module.send(&send_request)), Ok(()));
        assert_eq!(module.user.faults[1], Some(FaultExpression::NoBestFitDeliveryPoint));
        assert_eq!(module.lower_layer.count, 0);
    }

    #[test]
    fn reports_failed_transmission() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_invitations[0] = Some(noted_assertion(2, 0));

        let mut module = pools.module(1, false);
        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None, None).unwrap();

        module.lower_layer.failing = true;

        assert_eq!(block_on(module.send(&send_request)), Ok(()));
        assert_eq!(module.user.faults[0], Some(FaultExpression::TransmissionFailed));
    }

    #[test]
    fn sends_through_remote_ams_gateway() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, ROLE_NUMBER_REMOTE_AMS));
        pools.noted_subscriptions[0] = Some(noted_assertion(2, -2));

        let mut module = pools.module(1, false);
        let send_request = SendRequest::new(2, 4, 5, 6, None, None, 1, Some(&[7]), None).unwrap();

        assert_eq!(block_on(module.send(&send_request)), Ok(()));
        assert_eq!(module.lower_layer.count, 1);
        assert_eq!(module.lower_layer.addresses[0], 200);

        let application_ams_message = ApplicationAmsMessage::new(module.lower_layer.transport_service_data_unit(0)).unwrap();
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
        let announce_request = AnnounceRequest::new(0, 0, 3, 5, None, None, 0, None, None).unwrap();

        assert_eq!(block_on(module.send(&announce_request)), Ok(()));
        assert_eq!(module.lower_layer.count, 2);
        assert_eq!(module.lower_layer.addresses[..2], [200, 300]);
    }

    #[test]
    fn times_out_queries() {
        let mut pools = Pools::new();

        pools.noted_modules[0] = Some(noted_module(0, 2, 3));
        pools.noted_invitations[0] = Some(noted_assertion(2, 0));

        let mut module = pools.module(1, false);
        let query_request = QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None, Some(Duration::from_secs(5)), 7).unwrap();

        assert_eq!(block_on(module.send(&query_request)), Ok(()));
        assert_eq!(block_on(module.send(&query_request)), Ok(()));
        assert_eq!(module.user.faults[0], Some(FaultExpression::DuplicateContext));

        module.clock.now = Duration::from_secs(4);

        assert_eq!(block_on(module.poll()), Ok(()));
        assert_eq!(module.user.fault_count, 1);

        module.clock.now = Duration::from_secs(5);

        assert_eq!(block_on(module.poll()), Ok(()));
        assert_eq!(module.user.faults[1], Some(FaultExpression::QueryTimedOut { context: 7 }));
        assert!(!module.module_state.is_pending_query(7));
    }

    #[test]
    fn discards_ill_formed_messages() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let transport_indication = TransportIndication::new(&[0u8; 8], 100u32, 0);

        assert_eq!(block_on(module.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(module.user.fault_count, 0);
        assert_eq!(module.user.message_count, 0);
    }

    #[test]
    fn interrogates_configuration_servers_to_locate_registrar() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, None, None).unwrap();

        assert_eq!(block_on(module.send(&register_request)), Ok(()));
        assert_eq!(module.meta_ams_module_state.registration_state, RegistrationState::LocatingRegistrar);
        assert_eq!(module.meta_ams_lower_layer.count(), 1);
        assert_eq!(module.meta_ams_lower_layer.message(0).destination, CONFIGURATION_SERVER_ADDRESS);
        assert_eq!(module.meta_ams_lower_layer.message(0).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::RegistrarQuery);

        module.clock.now = Duration::from_secs(5);

        assert_eq!(block_on(module.poll()), Ok(()));
        assert_eq!(module.meta_ams_lower_layer.count(), 2);
        assert_eq!(module.meta_ams_lower_layer.message(1).destination, 11);

        let registrar_unknown = TestMessage::new(MetaAmsProtocolDataUnitType::RegistrarUnknown, 0, 0, 0, 1, &[]);
        let transport_indication = TransportIndication::new(&registrar_unknown.buffer[..registrar_unknown.length], 11, 0);

        assert_eq!(block_on(module.meta_ams_transport_indication(&transport_indication)), Ok(()));
        assert_eq!(module.meta_ams_module_state.registration_state, RegistrationState::Unregistered);
        assert_eq!(module.user.faults[0], Some(FaultExpression::RegistrarLocationFailed));
    }

    #[test]
    fn times_out_registration() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, None, None).unwrap();

        module.meta_ams_module_state.registrar_address = Some(REGISTRAR_ADDRESS);

        assert_eq!(block_on(module.send(&register_request)), Ok(()));
        assert_eq!(module.meta_ams_lower_layer.message(0).destination, REGISTRAR_ADDRESS);
        assert_eq!(module.meta_ams_lower_layer.message(0).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::ModuleRegistration);

        module.clock.now = Duration::from_secs(4);

        assert_eq!(block_on(module.poll()), Ok(()));
        assert_eq!(module.user.fault_count, 0);

        module.clock.now = Duration::from_secs(5);

        assert_eq!(block_on(module.poll()), Ok(()));
        assert_eq!(module.user.faults[0], Some(FaultExpression::RegistrationTimedOut));
        assert_eq!(module.meta_ams_module_state.registration_state, RegistrationState::Unregistered);
    }

    #[test]
    fn stops_when_declared_dead() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let you_are_dead = TestMessage::new(MetaAmsProtocolDataUnitType::YouAreDead, VENTURE_NUMBER, 0, 0, 0, &[]);
        let transport_indication = TransportIndication::new(&you_are_dead.buffer[..you_are_dead.length], REGISTRAR_ADDRESS, 0);
        let assert_subscription_request = AssertSubscriptionRequest::new(5, BEST_EFFORT, None, None, 0, 0, 0).unwrap();

        module.meta_ams_module_state.registrar_address = Some(REGISTRAR_ADDRESS);
        module.meta_ams_module_state.registration_state = RegistrationState::Registered;

        assert_eq!(block_on(module.meta_ams_transport_indication(&transport_indication)), Ok(()));
        assert_eq!(module.meta_ams_module_state.registration_state, RegistrationState::Stopped);
        assert_eq!(module.user.module_is_dead_count, 1);
        assert_eq!(block_on(module.send(&assert_subscription_request)), Ok(()));
        assert_eq!(block_on(module.meta_ams_transport_indication(&transport_indication)), Ok(()));
        assert_eq!(block_on(module.poll()), Ok(()));
        assert_eq!(module.meta_ams_lower_layer.count(), 0);
        assert_eq!(module.user.module_is_dead_count, 1);
        assert_eq!(module.user.assert_subscription_count, 0);
    }

    #[test]
    fn reports_failed_meta_ams_transmission() {
        let mut pools = Pools::new();
        let mut module = pools.module(1, false);
        let register_request = RegisterRequest::new(b"application", b"authority", 0, 3, None, None).unwrap();

        module.meta_ams_lower_layer.failing = true;

        assert_eq!(block_on(module.send(&register_request)), Ok(()));
        assert_eq!(module.user.faults[0], Some(FaultExpression::TransmissionFailed));
    }
}
