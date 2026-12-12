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

use ccsds_io_rs::sender::Sender;

use crate::function::Destination;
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
pub struct Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, User> {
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
    pub lower_layer: LowerLayer,
    pub user: User,
    pub transmission_buffer: &'s mut [u8],
    pub envelope_buffer: &'s mut [u8],
    pub reception_buffer: &'s mut [u8],
}

impl<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, User> Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, User> {
    /// CCSDS 735.1-B-1 - 4.3 Application AMS Communication Procedures
    #[allow(clippy::too_many_arguments)]
    pub fn new(management_information_base: ManagementInformationBase, clock: ModuleClock, module_state: ModuleState<'s, Address>, checksum_flag: bool, lower_layer: LowerLayer, user: User, transmission_buffer: &'s mut [u8], envelope_buffer: &'s mut [u8], reception_buffer: &'s mut [u8]) -> Self {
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
            lower_layer,
            user,
            transmission_buffer,
            envelope_buffer,
            reception_buffer,
        }
    }
}

impl<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, User, UserError> Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase,
    ModuleClock: Clock,
    Address: Clone,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError>,
{
    /// CCSDS 735.1-B-1 - 4.3.8 Receive
    pub async fn transport_indication(&mut self, transport_indication: &TransportIndication<'_, Address>) -> Result<(), ModuleError<ManagementInformationBase::Error, UserError>> {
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
        let now = self.clock.now();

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

impl<'s, 'r, ManagementInformationBase, ModuleClock, Address, LowerLayer, User, UserError> Sender<PublishRequest<'r>> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase,
    ModuleClock: Clock,
    Address: Clone,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.3.2 Publish
    async fn send(&mut self, publish_request: &PublishRequest<'r>) -> Result<(), Self::Error> {
        self.publish(publish_request).await
    }
}

impl<'s, 'r, ManagementInformationBase, ModuleClock, Address, LowerLayer, User, UserError> Sender<SendRequest<'r>> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase,
    ModuleClock: Clock,
    Address: Clone,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.3.4 Send
    async fn send(&mut self, send_request: &SendRequest<'r>) -> Result<(), Self::Error> {
        let private_message_transmission = self.send_procedure.send(&self.management_information_base, &self.module_state, send_request);
        let message_parameters = self.message_parameters(MessageType::Unary, send_request.subject_number, send_request.priority, send_request.flow_label, send_request.context.unwrap_or(0), send_request.application_data);

        self.transmit_privately(private_message_transmission, &message_parameters, send_request.continuum_number_of_destination, send_request.unit_number_of_destination, send_request.module_number_of_destination, send_request.priority, send_request.flow_label).await
    }
}

impl<'s, 'r, ManagementInformationBase, ModuleClock, Address, LowerLayer, User, UserError> Sender<QueryRequest<'r>> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase,
    ModuleClock: Clock,
    Address: Clone,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError>,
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

impl<'s, 'r, ManagementInformationBase, ModuleClock, Address, LowerLayer, User, UserError> Sender<ReplyRequest<'r>> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase,
    ModuleClock: Clock,
    Address: Clone,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError>,
{
    type Error = ModuleError<ManagementInformationBase::Error, UserError>;

    /// CCSDS 735.1-B-1 - 4.3.6 Reply
    async fn send(&mut self, reply_request: &ReplyRequest<'r>) -> Result<(), Self::Error> {
        let private_message_transmission = self.reply_procedure.reply(&self.management_information_base, &self.module_state, reply_request);
        let message_parameters = self.message_parameters(MessageType::Reply, reply_request.subject_number, reply_request.priority, reply_request.flow_label, reply_request.context, reply_request.application_data);

        self.transmit_privately(private_message_transmission, &message_parameters, reply_request.continuum_number_of_destination, reply_request.unit_number_of_destination, reply_request.module_number_of_destination, reply_request.priority, reply_request.flow_label).await
    }
}

impl<'s, 'r, ManagementInformationBase, ModuleClock, Address, LowerLayer, User, UserError> Sender<AnnounceRequest<'r>> for Module<'s, ManagementInformationBase, ModuleClock, Address, LowerLayer, User>
where
    ManagementInformationBase: ModuleManagementInformationBase,
    ModuleClock: Clock,
    Address: Clone,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<FaultIndication, Error = UserError> + for<'p> Sender<MessageIndication<'p>, Error = UserError> + for<'p> Sender<QueryIndication<'p>, Error = UserError> + for<'p> Sender<ReplyIndication<'p>, Error = UserError>,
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
}
