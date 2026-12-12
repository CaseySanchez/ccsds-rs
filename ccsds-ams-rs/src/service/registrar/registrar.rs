pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsIndication;
pub use crate::function::Outbox;
pub use crate::function::configuration_server_interrogation_procedure::configuration_server_interrogation_procedure::ConfigurationServerInterrogationProcedure;
pub use crate::function::heartbeat_procedure::heartbeat_procedure::HeartbeatProcedure;
pub use crate::function::invitation_assertion_procedure::invitation_assertion_procedure::InvitationAssertionProcedure;
pub use crate::function::invitation_cancellation_procedure::invitation_cancellation_procedure::InvitationCancellationProcedure;
pub use crate::function::module_registration_procedure::module_registration_procedure::ModuleRegistrationProcedure;
pub use crate::function::reconnection_procedure::reconnection_procedure::ReconnectionProcedure;
pub use crate::function::registrar_initialization_procedure::registrar_initialization_procedure::RegistrarInitializationProcedure;
pub use crate::function::registrar_state::registrar_state::RegistrarState;
pub use crate::function::resynchronization_procedure::resynchronization_procedure::ResynchronizationProcedure;
pub use crate::function::subscription_assertion_procedure::subscription_assertion_procedure::SubscriptionAssertionProcedure;
pub use crate::function::subscription_cancellation_procedure::subscription_cancellation_procedure::SubscriptionCancellationProcedure;
pub use crate::function::unregistration_procedure::unregistration_procedure::UnregistrationProcedure;
pub use crate::service::module::Clock;
pub use crate::service::registrar::RegistrarError;

use core::time::Duration;

use ccsds_io_rs::sender::Sender;

use crate::function::MetaAmsMessage;
use crate::function::MetaAmsProcedureError;
use crate::function::heartbeat_procedure::heartbeat_procedure::HeartbeatOutcome;
use crate::function::management_information_base::RegistrarManagementInformationBase;
use crate::function::receive_meta_ams_protocol_data_unit;
use crate::function::registrar_state::RegistrarStatus;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::service::asynchronous_message_service::FLOW_LABEL_DEFAULT;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
use crate::service::transport_service::TransportIndication;
use crate::service::transport_service::TransportRequest;

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub struct Registrar<'s, ManagementInformationBase, RegistrarClock, Address, LowerLayer, User> {
    pub management_information_base: ManagementInformationBase,
    pub clock: RegistrarClock,
    pub registrar_state: RegistrarState<'s, Address>,
    pub configuration_server_interrogation_procedure: ConfigurationServerInterrogationProcedure,
    pub registrar_initialization_procedure: RegistrarInitializationProcedure<'s>,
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
    pub user: User,
}

impl<'s, ManagementInformationBase, RegistrarClock, Address, LowerLayer, User> Registrar<'s, ManagementInformationBase, RegistrarClock, Address, LowerLayer, User> {
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    #[allow(clippy::too_many_arguments)]
    pub fn new(management_information_base: ManagementInformationBase, clock: RegistrarClock, registrar_state: RegistrarState<'s, Address>, meta_ams_configuration: MetaAmsConfiguration<'s>, outbox: Outbox<'s, Address>, lower_layer: LowerLayer, user: User) -> Self {
        Self {
            management_information_base,
            clock,
            registrar_state,
            configuration_server_interrogation_procedure: ConfigurationServerInterrogationProcedure::new(),
            registrar_initialization_procedure: RegistrarInitializationProcedure::new(meta_ams_configuration),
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
            user,
        }
    }
}

impl<'s, ManagementInformationBase, RegistrarClock, Address, LowerLayer, User, UserError> Registrar<'s, ManagementInformationBase, RegistrarClock, Address, LowerLayer, User>
where
    ManagementInformationBase: RegistrarManagementInformationBase<Address = Address>,
    RegistrarClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<MetaAmsIndication, Error = UserError>,
{
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub async fn transport_indication(&mut self, transport_indication: &TransportIndication<'_, Address>) -> Result<(), RegistrarError<ManagementInformationBase::Error, UserError>> {
        if self.registrar_state.status == RegistrarStatus::Stopped {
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
    pub async fn poll(&mut self) -> Result<(), RegistrarError<ManagementInformationBase::Error, UserError>> {
        if self.registrar_state.status == RegistrarStatus::Stopped {
            return Ok(());
        }

        let now = self.clock.now();
        let result = self.poll_meta_ams(now);

        self.conclude(result).await
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    fn receive_meta_ams_message(&mut self, meta_ams_message: &MetaAmsMessage<'_>, source_address: Address, now: Duration) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let management_information_base = &self.management_information_base;
        let registrar_state = &mut self.registrar_state;
        let outbox = &mut self.outbox;

        match meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type {
            MetaAmsProtocolDataUnitType::Rejection => self.registrar_initialization_procedure.receive_rejection(registrar_state, outbox),
            MetaAmsProtocolDataUnitType::RegistrarNoted => {
                self.registrar_initialization_procedure.receive_registrar_noted(registrar_state, source_address, now);

                Ok(())
            },
            MetaAmsProtocolDataUnitType::CellSpecification => self.registrar_initialization_procedure.receive_cell_specification(management_information_base, registrar_state, meta_ams_message),
            MetaAmsProtocolDataUnitType::Heartbeat => {
                self.heartbeat_procedure.receive_registrar_heartbeat(registrar_state, meta_ams_message, now);

                Ok(())
            },
            MetaAmsProtocolDataUnitType::ModuleRegistration => self.module_registration_procedure.admit(management_information_base, registrar_state, meta_ams_message, now, outbox),
            MetaAmsProtocolDataUnitType::IAmStarting | MetaAmsProtocolDataUnitType::ModuleHasStarted => self.module_registration_procedure.forward(registrar_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::IAmStopping => self.unregistration_procedure.forward(registrar_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::Reconnect => self.reconnection_procedure.respond(management_information_base, registrar_state, meta_ams_message, now, outbox),
            MetaAmsProtocolDataUnitType::CellStatus | MetaAmsProtocolDataUnitType::ModuleStatus => self.resynchronization_procedure.forward(management_information_base, registrar_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::Subscribe => self.subscription_assertion_procedure.forward(registrar_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::Unsubscribe => self.subscription_cancellation_procedure.forward(registrar_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::Invite => self.invitation_assertion_procedure.forward(registrar_state, meta_ams_message, outbox),
            MetaAmsProtocolDataUnitType::Disinvite => self.invitation_cancellation_procedure.forward(registrar_state, meta_ams_message, outbox),
            _ => Ok(()),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.3 Registrar Initialization
    fn initialize(&mut self, now: Duration) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let query_number = self.registrar_state.next_query_number();

        match self.configuration_server_interrogation_procedure.interrogate(&self.management_information_base, self.registrar_state.configuration_server_address.as_ref(), query_number, now) {
            Some((interrogation, address)) => {
                self.registrar_state.interrogation = Some(interrogation);

                self.registrar_initialization_procedure.announce(&self.management_information_base, &self.registrar_state, address, now, &mut self.outbox)
            },
            None => Ok(()),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    fn poll_meta_ams(&mut self, now: Duration) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        match self.registrar_state.interrogation {
            Some(mut interrogation) => {
                let address = self.configuration_server_interrogation_procedure.iterate(&self.management_information_base, &mut interrogation, now);

                self.registrar_state.interrogation = Some(interrogation);

                if let Some(address) = address
                    && let Err(meta_ams_procedure_error) = self.registrar_initialization_procedure.announce(&self.management_information_base, &self.registrar_state, address, now, &mut self.outbox)
                {
                    return Err(meta_ams_procedure_error);
                }
            },
            None if self.registrar_state.status == RegistrarStatus::Initializing => {
                if let Err(meta_ams_procedure_error) = self.initialize(now) {
                    return Err(meta_ams_procedure_error);
                }
            },
            None => {},
        }

        let heartbeat_outcome = match self.heartbeat_procedure.beat_registrar(&self.management_information_base, &mut self.registrar_state, now, &mut self.outbox) {
            Ok(heartbeat_outcome) => heartbeat_outcome,
            Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
        };

        if heartbeat_outcome == HeartbeatOutcome::Initialize
            && self.registrar_state.interrogation.is_none()
            && let Err(meta_ams_procedure_error) = self.initialize(now)
        {
            return Err(meta_ams_procedure_error);
        }

        self.resynchronization_procedure.resynchronize(&self.management_information_base, &mut self.registrar_state, now, &mut self.outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    async fn conclude(&mut self, result: Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>>) -> Result<(), RegistrarError<ManagementInformationBase::Error, UserError>> {
        match result {
            Ok(()) => self.flush().await,
            Err(MetaAmsProcedureError::SupplementaryDataError(_) | MetaAmsProcedureError::InvalidSupplementaryDataLength | MetaAmsProcedureError::InvalidMetaAmsEndpointName) => {
                self.outbox.clear();

                Ok(())
            },
            Err(meta_ams_procedure_error) => {
                self.outbox.clear();

                Err(RegistrarError::MetaAmsProcedureError(meta_ams_procedure_error))
            },
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    async fn flush(&mut self) -> Result<(), RegistrarError<ManagementInformationBase::Error, UserError>> {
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

            if self.lower_layer.send(&transport_request).await.is_err()
                && let Err(user_error) = self.user.send(&MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::TransmissionFailed))).await
            {
                self.outbox.clear();

                return Err(RegistrarError::UserError(user_error));
            }
        }

        for index in 0..self.outbox.indications.len() {
            if let Some(indication) = self.outbox.indications[index]
                && let Err(user_error) = self.user.send(&indication).await
            {
                self.outbox.clear();

                return Err(RegistrarError::UserError(user_error));
            }
        }

        self.outbox.clear();

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::MetaAmsIndication;
    use crate::function::registrar_state::RegistrarStatus;
    use crate::function::test::TestMessage;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
    use crate::service::test::CONFIGURATION_SERVER_ADDRESS;
    use crate::service::test::RegistrarPools;
    use crate::service::test::block_on;
    use crate::service::transport_service::TransportIndication;

    #[test]
    fn announces_to_configuration_server() {
        let mut registrar_pools = RegistrarPools::new();
        let mut registrar = registrar_pools.registrar(0);

        assert_eq!(block_on(registrar.poll()), Ok(()));
        assert_eq!(registrar.lower_layer.count(), 1);
        assert_eq!(registrar.lower_layer.message(0).destination, CONFIGURATION_SERVER_ADDRESS);
        assert_eq!(registrar.lower_layer.message(0).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::AnnounceRegistrar);

        registrar.clock.now = Duration::from_secs(5);

        assert_eq!(block_on(registrar.poll()), Ok(()));
        assert_eq!(registrar.lower_layer.count(), 2);
        assert_eq!(registrar.lower_layer.message(1).destination, 11);

        let registrar_noted = TestMessage::new(MetaAmsProtocolDataUnitType::RegistrarNoted, 0, 0, 0, 0, &[]);
        let transport_indication = TransportIndication::new(&registrar_noted.buffer[..registrar_noted.length], 11, 0);

        assert_eq!(block_on(registrar.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(registrar.registrar_state.status, RegistrarStatus::Running);
        assert_eq!(registrar.registrar_state.configuration_server_address, Some(11));
    }

    #[test]
    fn ceases_operations_on_rejection() {
        let mut registrar_pools = RegistrarPools::new();
        let mut registrar = registrar_pools.registrar(0);
        let rejection = TestMessage::new(MetaAmsProtocolDataUnitType::Rejection, 0, 0, 0, 0, &[0]);
        let transport_indication = TransportIndication::new(&rejection.buffer[..rejection.length], CONFIGURATION_SERVER_ADDRESS, 0);

        assert_eq!(block_on(registrar.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(registrar.registrar_state.status, RegistrarStatus::Stopped);
        assert_eq!(registrar.user.indications[0], Some(MetaAmsIndication::CeaseOperations));
        assert_eq!(block_on(registrar.poll()), Ok(()));
        assert_eq!(block_on(registrar.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(registrar.lower_layer.count(), 0);
        assert_eq!(registrar.user.count, 1);
    }

    #[test]
    fn reports_failed_transmission() {
        let mut registrar_pools = RegistrarPools::new();
        let mut registrar = registrar_pools.registrar(0);

        registrar.lower_layer.failing = true;

        assert_eq!(block_on(registrar.poll()), Ok(()));
        assert_eq!(registrar.user.indications[0], Some(MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::TransmissionFailed))));
    }

    #[test]
    fn discards_ill_formed_protocol_data_units() {
        let mut registrar_pools = RegistrarPools::new();
        let mut registrar = registrar_pools.registrar(0);
        let transport_indication = TransportIndication::new(&[0xFF; 3], CONFIGURATION_SERVER_ADDRESS, 0);

        assert_eq!(block_on(registrar.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(registrar.lower_layer.count(), 0);
        assert_eq!(registrar.user.count, 0);
    }
}
