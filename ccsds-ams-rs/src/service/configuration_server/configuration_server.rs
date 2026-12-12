pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsIndication;
pub use crate::function::Outbox;
pub use crate::function::configuration_server_initialization_procedure::configuration_server_initialization_procedure::ConfigurationServerInitializationProcedure;
pub use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
pub use crate::function::heartbeat_procedure::heartbeat_procedure::HeartbeatProcedure;
pub use crate::function::registrar_initialization_procedure::registrar_initialization_procedure::RegistrarInitializationProcedure;
pub use crate::function::registrar_location_procedure::registrar_location_procedure::RegistrarLocationProcedure;
pub use crate::service::configuration_server::ConfigurationServerError;
pub use crate::service::module::Clock;

use core::time::Duration;

use ccsds_io_rs::sender::Sender;

use crate::function::MetaAmsMessage;
use crate::function::MetaAmsProcedureError;
use crate::function::configuration_server_state::ConfigurationServerStatus;
use crate::function::management_information_base::ConfigurationServerManagementInformationBase;
use crate::function::receive_meta_ams_protocol_data_unit;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::service::asynchronous_message_service::FLOW_LABEL_DEFAULT;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
use crate::service::transport_service::TransportIndication;
use crate::service::transport_service::TransportRequest;

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub struct ConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address, LowerLayer, User> {
    pub management_information_base: ManagementInformationBase,
    pub clock: ConfigurationServerClock,
    pub configuration_server_state: ConfigurationServerState<'s, Address>,
    pub configuration_server_initialization_procedure: ConfigurationServerInitializationProcedure<'s>,
    pub registrar_initialization_procedure: RegistrarInitializationProcedure<'s>,
    pub registrar_location_procedure: RegistrarLocationProcedure<'s>,
    pub heartbeat_procedure: HeartbeatProcedure<'s>,
    pub outbox: Outbox<'s, Address>,
    pub lower_layer: LowerLayer,
    pub user: User,
}

impl<'s, ManagementInformationBase, ConfigurationServerClock, Address, LowerLayer, User> ConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address, LowerLayer, User> {
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    #[allow(clippy::too_many_arguments)]
    pub fn new(management_information_base: ManagementInformationBase, clock: ConfigurationServerClock, configuration_server_state: ConfigurationServerState<'s, Address>, meta_ams_configuration: MetaAmsConfiguration<'s>, outbox: Outbox<'s, Address>, lower_layer: LowerLayer, user: User) -> Self {
        Self {
            management_information_base,
            clock,
            configuration_server_state,
            configuration_server_initialization_procedure: ConfigurationServerInitializationProcedure::new(meta_ams_configuration),
            registrar_initialization_procedure: RegistrarInitializationProcedure::new(meta_ams_configuration),
            registrar_location_procedure: RegistrarLocationProcedure::new(meta_ams_configuration),
            heartbeat_procedure: HeartbeatProcedure::new(meta_ams_configuration),
            outbox,
            lower_layer,
            user,
        }
    }
}

impl<'s, ManagementInformationBase, ConfigurationServerClock, Address, LowerLayer, User, UserError> ConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address, LowerLayer, User>
where
    ManagementInformationBase: ConfigurationServerManagementInformationBase<Address = Address>,
    ConfigurationServerClock: Clock,
    Address: Clone + PartialEq,
    LowerLayer: for<'p> Sender<TransportRequest<'p, Address>>,
    User: Sender<MetaAmsIndication, Error = UserError>,
{
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub async fn transport_indication(&mut self, transport_indication: &TransportIndication<'_, Address>) -> Result<(), ConfigurationServerError<ManagementInformationBase::Error, UserError>> {
        if self.configuration_server_state.status == ConfigurationServerStatus::Stopped {
            return Ok(());
        }

        let meta_ams_message = match receive_meta_ams_protocol_data_unit(&self.management_information_base, transport_indication.transport_service_data_unit) {
            Ok(meta_ams_message) => meta_ams_message,
            Err(_) => return Ok(()),
        };

        let now = self.clock.now();
        let result = self.receive_meta_ams_message(&meta_ams_message, now);

        self.conclude(result).await
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub async fn poll(&mut self) -> Result<(), ConfigurationServerError<ManagementInformationBase::Error, UserError>> {
        if self.configuration_server_state.status == ConfigurationServerStatus::Stopped {
            return Ok(());
        }

        let now = self.clock.now();

        let result = match self.configuration_server_initialization_procedure.initialize(&self.management_information_base, &mut self.configuration_server_state, now, &mut self.outbox) {
            Ok(()) => match self.heartbeat_procedure.beat_configuration_server(&self.management_information_base, &mut self.configuration_server_state, now, &mut self.outbox) {
                Ok(_) => Ok(()),
                Err(meta_ams_procedure_error) => Err(meta_ams_procedure_error),
            },
            Err(meta_ams_procedure_error) => Err(meta_ams_procedure_error),
        };

        self.conclude(result).await
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    fn receive_meta_ams_message(&mut self, meta_ams_message: &MetaAmsMessage<'_>, now: Duration) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        match meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type {
            MetaAmsProtocolDataUnitType::IAmRunning => self.configuration_server_initialization_procedure.cease(&mut self.configuration_server_state, &mut self.outbox),
            MetaAmsProtocolDataUnitType::AnnounceRegistrar => self.registrar_initialization_procedure.note_registrar(&self.management_information_base, &mut self.configuration_server_state, meta_ams_message, now, &mut self.outbox),
            MetaAmsProtocolDataUnitType::RegistrarQuery => self.registrar_location_procedure.respond(&self.management_information_base, &self.configuration_server_state, meta_ams_message, now, &mut self.outbox),
            MetaAmsProtocolDataUnitType::Heartbeat => {
                self.heartbeat_procedure.receive_configuration_server_heartbeat(&mut self.configuration_server_state, meta_ams_message, now);

                Ok(())
            },
            _ => Ok(()),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    async fn conclude(&mut self, result: Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>>) -> Result<(), ConfigurationServerError<ManagementInformationBase::Error, UserError>> {
        match result {
            Ok(()) => self.flush().await,
            Err(MetaAmsProcedureError::SupplementaryDataError(_) | MetaAmsProcedureError::InvalidSupplementaryDataLength | MetaAmsProcedureError::InvalidMetaAmsEndpointName) => {
                self.outbox.clear();

                Ok(())
            },
            Err(meta_ams_procedure_error) => {
                self.outbox.clear();

                Err(ConfigurationServerError::MetaAmsProcedureError(meta_ams_procedure_error))
            },
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    async fn flush(&mut self) -> Result<(), ConfigurationServerError<ManagementInformationBase::Error, UserError>> {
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

                return Err(ConfigurationServerError::UserError(user_error));
            }
        }

        for index in 0..self.outbox.indications.len() {
            if let Some(indication) = self.outbox.indications[index]
                && let Err(user_error) = self.user.send(&indication).await
            {
                self.outbox.clear();

                return Err(ConfigurationServerError::UserError(user_error));
            }
        }

        self.outbox.clear();

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::MetaAmsIndication;
    use crate::function::configuration_server_state::ConfigurationServerStatus;
    use crate::function::test::TestMessage;
    use crate::function::test::VENTURE_NUMBER;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
    use crate::service::test::ConfigurationServerPools;
    use crate::service::test::block_on;
    use crate::service::transport_service::TransportIndication;

    #[test]
    fn announces_itself_and_answers_registrar_queries() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut configuration_server = configuration_server_pools.configuration_server();

        assert_eq!(block_on(configuration_server.poll()), Ok(()));
        assert_eq!(configuration_server.lower_layer.count(), 1);
        assert_eq!(configuration_server.lower_layer.message(0).destination, 11);
        assert_eq!(configuration_server.lower_layer.message(0).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::IAmRunning);

        let registrar_query = TestMessage::new(MetaAmsProtocolDataUnitType::RegistrarQuery, VENTURE_NUMBER, 0, 3, 9, b"host:21\0");
        let transport_indication = TransportIndication::new(&registrar_query.buffer[..registrar_query.length], 21, 0);

        assert_eq!(block_on(configuration_server.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(configuration_server.lower_layer.count(), 2);
        assert_eq!(configuration_server.lower_layer.message(1).destination, 21);
        assert_eq!(configuration_server.lower_layer.message(1).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::RegistrarUnknown);
    }

    #[test]
    fn ceases_operations_on_i_am_running() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut configuration_server = configuration_server_pools.configuration_server();
        let i_am_running = TestMessage::new(MetaAmsProtocolDataUnitType::IAmRunning, 0, 0, 0, 0, &[]);
        let transport_indication = TransportIndication::new(&i_am_running.buffer[..i_am_running.length], 11, 0);

        assert_eq!(block_on(configuration_server.transport_indication(&transport_indication)), Ok(()));
        assert_eq!(configuration_server.configuration_server_state.status, ConfigurationServerStatus::Stopped);
        assert_eq!(configuration_server.user.indications[0], Some(MetaAmsIndication::CeaseOperations));
        assert_eq!(block_on(configuration_server.poll()), Ok(()));
        assert_eq!(configuration_server.lower_layer.count(), 0);
    }

    #[test]
    fn reports_failed_transmission() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut configuration_server = configuration_server_pools.configuration_server();

        configuration_server.lower_layer.failing = true;

        assert_eq!(block_on(configuration_server.poll()), Ok(()));
        assert_eq!(configuration_server.user.indications[0], Some(MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::TransmissionFailed))));
    }
}
