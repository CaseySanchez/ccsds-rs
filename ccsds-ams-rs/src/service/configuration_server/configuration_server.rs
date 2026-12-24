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

use crate::function::MetaAmsMessage;
use crate::function::MetaAmsProcedureError;
use crate::function::configuration_server_state::ConfigurationServerStatus;
use crate::function::management_information_base::ConfigurationServerManagementInformationBase;
use crate::function::receive_meta_ams_protocol_data_unit;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::service::asynchronous_message_service::FLOW_LABEL_DEFAULT;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
use crate::service::transport_service::transport_indication::TransportIndication;
use crate::service::transport_service::transport_request::TransportRequest;

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub struct ConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address> {
    pub management_information_base: ManagementInformationBase,
    pub clock: ConfigurationServerClock,
    pub configuration_server_state: ConfigurationServerState<'s, Address>,
    pub configuration_server_initialization_procedure: ConfigurationServerInitializationProcedure<'s>,
    pub registrar_initialization_procedure: RegistrarInitializationProcedure<'s>,
    pub registrar_location_procedure: RegistrarLocationProcedure<'s>,
    pub heartbeat_procedure: HeartbeatProcedure<'s>,
    pub outbox: Outbox<'s, Address>,
}

impl<'s, ManagementInformationBase, ConfigurationServerClock, Address> ConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address> {
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    #[allow(clippy::too_many_arguments)]
    pub fn new(management_information_base: ManagementInformationBase, clock: ConfigurationServerClock, configuration_server_state: ConfigurationServerState<'s, Address>, meta_ams_configuration: MetaAmsConfiguration<'s>, outbox: Outbox<'s, Address>) -> Self {
        Self {
            management_information_base,
            clock,
            configuration_server_state,
            configuration_server_initialization_procedure: ConfigurationServerInitializationProcedure::new(meta_ams_configuration),
            registrar_initialization_procedure: RegistrarInitializationProcedure::new(meta_ams_configuration),
            registrar_location_procedure: RegistrarLocationProcedure::new(meta_ams_configuration),
            heartbeat_procedure: HeartbeatProcedure::new(meta_ams_configuration),
            outbox,
        }
    }
}

impl<'s, ManagementInformationBase, ConfigurationServerClock, Address> ConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address>
where
    ManagementInformationBase: ConfigurationServerManagementInformationBase<Address = Address>,
    ConfigurationServerClock: Clock,
    Address: Clone + PartialEq,
{
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn transport_indication(&mut self, transport_indication: TransportIndication<'_, Address>) -> ConfigurationServerOutputs<'_, 's, Address, ManagementInformationBase::Error> {
        if self.configuration_server_state.status == ConfigurationServerStatus::Stopped {
            return self.outputs(None);
        }

        let meta_ams_message = match receive_meta_ams_protocol_data_unit(&self.management_information_base, transport_indication.transport_service_data_unit) {
            Ok(meta_ams_message) => meta_ams_message,
            Err(_) => return self.outputs(None),
        };

        let now = self.clock.now();
        let result = self.receive_meta_ams_message(&meta_ams_message, now);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn expire_timers(&mut self) -> ConfigurationServerOutputs<'_, 's, Address, ManagementInformationBase::Error> {
        if self.configuration_server_state.status == ConfigurationServerStatus::Stopped {
            return self.outputs(None);
        }

        let now = self.clock.now();

        let result = match self.configuration_server_initialization_procedure.initialize(&self.management_information_base, &mut self.configuration_server_state, now, &mut self.outbox) {
            Ok(()) => match self.heartbeat_procedure.beat_configuration_server(&self.management_information_base, &mut self.configuration_server_state, now, &mut self.outbox) {
                Ok(_) => Ok(()),
                Err(meta_ams_procedure_error) => Err(meta_ams_procedure_error),
            },
            Err(meta_ams_procedure_error) => Err(meta_ams_procedure_error),
        };

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn next_expiration(&self) -> Option<Duration> {
        if self.configuration_server_state.status == ConfigurationServerStatus::Stopped {
            return None;
        }

        let initialization = self.configuration_server_initialization_procedure.next_expiration(&self.management_information_base, &self.configuration_server_state);
        let heartbeat = self.heartbeat_procedure.next_configuration_server_expiration(&self.management_information_base, &self.configuration_server_state);

        initialization.into_iter().chain(heartbeat).min()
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
    fn conclude(&mut self, result: Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>>) -> ConfigurationServerOutputs<'_, 's, Address, ManagementInformationBase::Error> {
        match result {
            Ok(()) => self.outputs(None),
            Err(MetaAmsProcedureError::SupplementaryDataError(_) | MetaAmsProcedureError::InvalidSupplementaryDataLength | MetaAmsProcedureError::InvalidMetaAmsEndpointName) => {
                self.outbox.clear();

                self.outputs(None)
            },
            Err(meta_ams_procedure_error) => {
                self.outbox.clear();

                self.outputs(Some(ConfigurationServerError::MetaAmsProcedureError(meta_ams_procedure_error)))
            },
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    fn outputs(&mut self, configuration_server_error: Option<ConfigurationServerError<ManagementInformationBase::Error>>) -> ConfigurationServerOutputs<'_, 's, Address, ManagementInformationBase::Error> {
        ConfigurationServerOutputs {
            outbox: &mut self.outbox,
            configuration_server_error,
        }
    }
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigurationServerOutput<'o, Address> {
    TransportRequest(TransportRequest<'o, Address>),
    MetaAmsIndication(MetaAmsIndication),
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
#[must_use]
pub struct ConfigurationServerOutputs<'r, 's, Address, ManagementInformationBaseError> {
    outbox: &'r mut Outbox<'s, Address>,
    configuration_server_error: Option<ConfigurationServerError<ManagementInformationBaseError>>,
}

impl<'r, 's, Address, ManagementInformationBaseError> ConfigurationServerOutputs<'r, 's, Address, ManagementInformationBaseError> {
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn poll(&mut self) -> Result<Option<ConfigurationServerOutput<'_, Address>>, ConfigurationServerError<ManagementInformationBaseError>> {
        if let Some(transmission) = self.outbox.take_transmission() {
            let transport_service_data_unit = self.outbox.message(transmission.start, transmission.end);

            return Ok(Some(ConfigurationServerOutput::TransportRequest(TransportRequest::new(transport_service_data_unit, transmission.address, FLOW_LABEL_DEFAULT))));
        }

        if let Some(meta_ams_indication) = self.outbox.take_indication() {
            return Ok(Some(ConfigurationServerOutput::MetaAmsIndication(meta_ams_indication)));
        }

        match self.configuration_server_error.take() {
            Some(configuration_server_error) => Err(configuration_server_error),
            None => Ok(None),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn transmission_failed(&mut self) -> MetaAmsIndication {
        MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::TransmissionFailed))
    }
}

impl<'r, 's, Address, ManagementInformationBaseError> Drop for ConfigurationServerOutputs<'r, 's, Address, ManagementInformationBaseError> {
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    fn drop(&mut self) {
        self.outbox.clear();
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::MetaAmsIndication;
    use crate::function::configuration_server_state::ConfigurationServerStatus;
    use crate::function::test::TestMessage;
    use crate::function::test::VENTURE_NUMBER;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
    use crate::service::test::CONFIGURATION_SERVER_ADDRESS;
    use crate::service::test::ConfigurationServerPools;
    use crate::service::test::MetaAmsRecorder;
    use crate::service::transport_service::transport_indication::TransportIndication;

    #[test]
    fn announces_itself_and_answers_registrar_queries() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut configuration_server = configuration_server_pools.configuration_server();
        let mut meta_ams_recorder = MetaAmsRecorder::new(CONFIGURATION_SERVER_ADDRESS);

        assert_eq!(meta_ams_recorder.record_configuration_server_outputs(configuration_server.expire_timers()), Ok(()));
        assert_eq!(meta_ams_recorder.lower_layer.count(), 1);
        assert_eq!(meta_ams_recorder.lower_layer.message(0).destination, 11);
        assert_eq!(meta_ams_recorder.lower_layer.message(0).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::IAmRunning);

        let registrar_query = TestMessage::new(MetaAmsProtocolDataUnitType::RegistrarQuery, VENTURE_NUMBER, 0, 3, 9, b"host:21\0");
        let transport_indication = TransportIndication::new(&registrar_query.buffer[..registrar_query.length], 21, 0);

        assert_eq!(meta_ams_recorder.record_configuration_server_outputs(configuration_server.transport_indication(transport_indication)), Ok(()));
        assert_eq!(meta_ams_recorder.lower_layer.count(), 2);
        assert_eq!(meta_ams_recorder.lower_layer.message(1).destination, 21);
        assert_eq!(meta_ams_recorder.lower_layer.message(1).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::RegistrarUnknown);
    }

    #[test]
    fn ceases_operations_on_i_am_running() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut configuration_server = configuration_server_pools.configuration_server();
        let mut meta_ams_recorder = MetaAmsRecorder::new(CONFIGURATION_SERVER_ADDRESS);
        let i_am_running = TestMessage::new(MetaAmsProtocolDataUnitType::IAmRunning, 0, 0, 0, 0, &[]);
        let transport_indication = TransportIndication::new(&i_am_running.buffer[..i_am_running.length], 11, 0);

        assert_eq!(meta_ams_recorder.record_configuration_server_outputs(configuration_server.transport_indication(transport_indication)), Ok(()));
        assert_eq!(configuration_server.configuration_server_state.status, ConfigurationServerStatus::Stopped);
        assert_eq!(meta_ams_recorder.user.indications[0], Some(MetaAmsIndication::CeaseOperations));
        assert_eq!(meta_ams_recorder.record_configuration_server_outputs(configuration_server.expire_timers()), Ok(()));
        assert_eq!(meta_ams_recorder.lower_layer.count(), 0);
    }

    #[test]
    fn reports_failed_transmission() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut configuration_server = configuration_server_pools.configuration_server();
        let mut meta_ams_recorder = MetaAmsRecorder::new(CONFIGURATION_SERVER_ADDRESS);

        meta_ams_recorder.lower_layer.failing = true;

        assert_eq!(meta_ams_recorder.record_configuration_server_outputs(configuration_server.expire_timers()), Ok(()));
        assert_eq!(meta_ams_recorder.user.indications[0], Some(MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::TransmissionFailed))));
    }

    #[test]
    fn reports_next_expiration() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut configuration_server = configuration_server_pools.configuration_server();
        let mut meta_ams_recorder = MetaAmsRecorder::new(CONFIGURATION_SERVER_ADDRESS);

        assert_eq!(configuration_server.next_expiration(), Some(Duration::ZERO));
        assert_eq!(meta_ams_recorder.record_configuration_server_outputs(configuration_server.expire_timers()), Ok(()));
        assert_eq!(configuration_server.next_expiration(), Some(Duration::from_secs(10)));

        configuration_server.configuration_server_state.status = ConfigurationServerStatus::Stopped;

        assert_eq!(configuration_server.next_expiration(), None);
    }
}
