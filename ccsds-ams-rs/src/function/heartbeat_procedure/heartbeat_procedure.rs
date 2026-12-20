pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsMessage;
pub use crate::function::MetaAmsProcedureError;
pub use crate::function::Outbox;

use core::time::Duration;

use crate::function::MetaAmsIndication;
use crate::function::configuration_server_header;
use crate::function::configuration_server_state::ConfigurationServerStatus;
use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
use crate::function::management_information_base::ConfigurationServerManagementInformationBase;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::management_information_base::RegistrarManagementInformationBase;
use crate::function::meta_ams_module_state::RegistrationState;
use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
use crate::function::module_header;
use crate::function::module_state::module_state::ModuleState;
use crate::function::no_supplementary_data;
use crate::function::registrar_header;
use crate::function::registrar_state::RegistrarStatus;
use crate::function::registrar_state::registrar_state::RegistrarState;
use crate::function::store_meta_ams_protocol_data_unit;
use crate::function::transmit_meta_ams_protocol_data_unit;
use crate::function::transmit_to_cell;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;

/// CCSDS 735.1-B-1 - 5.1.3.3 Heartbeat Source
pub const HEARTBEAT_SOURCE_NOT_MODULE: u32 = 0;

/// CCSDS 735.1-B-1 - 4.2.7.1 Heartbeats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeartbeatOutcome {
    Sent,
    NotDue,
    Reconnect,
    Initialize,
}

/// CCSDS 735.1-B-1 - 4.2.7 Heartbeats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeartbeatProcedure<'c> {
    pub meta_ams_configuration: MetaAmsConfiguration<'c>,
}

impl<'c> HeartbeatProcedure<'c> {
    /// CCSDS 735.1-B-1 - 4.2.7 Heartbeats
    pub fn new(meta_ams_configuration: MetaAmsConfiguration<'c>) -> Self {
        Self { meta_ams_configuration }
    }

    /// CCSDS 735.1-B-1 - 4.2.7.1.4 Heartbeats
    pub fn beat_module<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &mut MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &ModuleState<'_, ManagementInformationBase::Address>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<HeartbeatOutcome, MetaAmsProcedureError<ManagementInformationBase::Error>> {
        if meta_ams_module_state.registration_state != RegistrationState::Registered {
            return Ok(HeartbeatOutcome::NotDue);
        }

        let module_heartbeat_interval = management_information_base.module_heartbeat_interval();

        if now.saturating_sub(meta_ams_module_state.heartbeat_received) > management_information_base.module_loss_imputation_interval() {
            meta_ams_module_state.registrar_address = None;
        }

        if now.saturating_sub(meta_ams_module_state.heartbeat_sent) < module_heartbeat_interval {
            return Ok(HeartbeatOutcome::NotDue);
        }

        let registrar_address = match meta_ams_module_state.registrar_address.clone() {
            Some(registrar_address) => registrar_address,
            None => return Ok(HeartbeatOutcome::Reconnect),
        };

        meta_ams_module_state.heartbeat_sent = now;

        let meta_ams_header = module_header(MetaAmsProtocolDataUnitType::Heartbeat, meta_ams_module_state, module_state, u32::from(module_state.module_number));

        match transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, no_supplementary_data, registrar_address, outbox) {
            Ok(()) => Ok(HeartbeatOutcome::Sent),
            Err(meta_ams_procedure_error) => Err(meta_ams_procedure_error),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.7.1.2 Heartbeats
    pub fn beat_registrar<ManagementInformationBase: RegistrarManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, registrar_state: &mut RegistrarState<'_, ManagementInformationBase::Address>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<HeartbeatOutcome, MetaAmsProcedureError<ManagementInformationBase::Error>> {
        if registrar_state.status != RegistrarStatus::Running {
            return Ok(HeartbeatOutcome::NotDue);
        }

        let registrar_heartbeat_interval = management_information_base.registrar_heartbeat_interval();
        let module_heartbeat_interval = management_information_base.module_heartbeat_interval();
        let missing_heartbeat_limit = management_information_base.missing_heartbeat_limit();
        let mut outcome = HeartbeatOutcome::NotDue;

        if now.saturating_sub(registrar_state.configuration_server_heartbeat_received) > registrar_heartbeat_interval * missing_heartbeat_limit {
            registrar_state.configuration_server_address = None;
        }

        if now.saturating_sub(registrar_state.configuration_server_heartbeat_sent) >= registrar_heartbeat_interval {
            match registrar_state.configuration_server_address.clone() {
                Some(configuration_server_address) => {
                    registrar_state.configuration_server_heartbeat_sent = now;

                    let meta_ams_header = registrar_header(MetaAmsProtocolDataUnitType::Heartbeat, registrar_state, HEARTBEAT_SOURCE_NOT_MODULE);

                    if let Err(meta_ams_procedure_error) = transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, no_supplementary_data, configuration_server_address, outbox) {
                        return Err(meta_ams_procedure_error);
                    }

                    outcome = HeartbeatOutcome::Sent;
                },
                None => outcome = HeartbeatOutcome::Initialize,
            }
        }

        for registered_module_index in 0..registrar_state.registered_modules.len() {
            let registered_module = match &registrar_state.registered_modules[registered_module_index] {
                Some(registered_module) if now.saturating_sub(registered_module.heartbeat_received) > management_information_base.module_loss_imputation_interval() => registered_module.clone(),
                _ => continue,
            };

            registrar_state.registered_modules[registered_module_index] = None;

            let you_are_dead_header = registrar_header(MetaAmsProtocolDataUnitType::YouAreDead, registrar_state, 0);

            if let Err(meta_ams_procedure_error) = transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &you_are_dead_header, now, no_supplementary_data, registered_module.address, outbox) {
                return Err(meta_ams_procedure_error);
            }

            let module_identifier = ModuleIdentifier {
                module_number: registered_module.module_number,
                unit_number: registrar_state.unit_number,
                role_number: registered_module.role_number,
            };

            let i_am_stopping_header = registrar_header(MetaAmsProtocolDataUnitType::IAmStopping, registrar_state, u32::from(module_identifier));

            let (message_start, message_end) = match store_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &i_am_stopping_header, now, no_supplementary_data, outbox) {
                Ok(range) => range,
                Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
            };

            if let Err(meta_ams_procedure_error) = transmit_to_cell(registrar_state, message_start, message_end, None, true, outbox) {
                return Err(meta_ams_procedure_error);
            }
        }

        if now.saturating_sub(registrar_state.module_heartbeat_sent) >= module_heartbeat_interval {
            registrar_state.module_heartbeat_sent = now;

            let meta_ams_header = registrar_header(MetaAmsProtocolDataUnitType::Heartbeat, registrar_state, HEARTBEAT_SOURCE_NOT_MODULE);

            if registrar_state.registered_modules.iter().any(|entry| entry.is_some()) {
                let (message_start, message_end) = match store_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, no_supplementary_data, outbox) {
                    Ok(range) => range,
                    Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
                };

                if let Err(meta_ams_procedure_error) = transmit_to_cell(registrar_state, message_start, message_end, None, false, outbox) {
                    return Err(meta_ams_procedure_error);
                }
            }
        }

        Ok(outcome)
    }

    /// CCSDS 735.1-B-1 - 4.2.7.1.1 Heartbeats
    pub fn beat_configuration_server<ManagementInformationBase: ConfigurationServerManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, configuration_server_state: &mut ConfigurationServerState<'_, ManagementInformationBase::Address>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<HeartbeatOutcome, MetaAmsProcedureError<ManagementInformationBase::Error>> {
        if configuration_server_state.status != ConfigurationServerStatus::Running {
            return Ok(HeartbeatOutcome::NotDue);
        }

        let registrar_heartbeat_interval = management_information_base.registrar_heartbeat_interval();
        let registrar_loss_imputation_interval = registrar_heartbeat_interval * management_information_base.missing_heartbeat_limit();

        for noted_registrar_index in 0..configuration_server_state.noted_registrars.len() {
            let (venture_number, unit_number) = match &configuration_server_state.noted_registrars[noted_registrar_index] {
                Some(noted_registrar) if now.saturating_sub(noted_registrar.heartbeat_received) > registrar_loss_imputation_interval => (noted_registrar.venture_number, noted_registrar.unit_number),
                _ => continue,
            };

            configuration_server_state.noted_registrars[noted_registrar_index] = None;

            if let Err(meta_ams_procedure_error) = outbox.indicate(MetaAmsIndication::RestartRegistrar { venture_number, unit_number }) {
                return Err(meta_ams_procedure_error);
            }
        }

        if now.saturating_sub(configuration_server_state.heartbeat_sent) < registrar_heartbeat_interval {
            return Ok(HeartbeatOutcome::NotDue);
        }

        configuration_server_state.heartbeat_sent = now;

        if configuration_server_state.noted_registrars.iter().all(|entry| entry.is_none()) {
            return Ok(HeartbeatOutcome::Sent);
        }

        let meta_ams_header = configuration_server_header(MetaAmsProtocolDataUnitType::Heartbeat, HEARTBEAT_SOURCE_NOT_MODULE);

        let (message_start, message_end) = match store_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, no_supplementary_data, outbox) {
            Ok(range) => range,
            Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
        };

        for noted_registrar in configuration_server_state.noted_registrars.iter().flatten() {
            if let Err(meta_ams_procedure_error) = outbox.transmit(noted_registrar.address.clone(), message_start, message_end) {
                return Err(meta_ams_procedure_error);
            }
        }

        Ok(HeartbeatOutcome::Sent)
    }

    /// CCSDS 735.1-B-1 - 4.2.7.1.4 Heartbeats
    pub fn next_module_expiration<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &MetaAmsModuleState<'_, ManagementInformationBase::Address>) -> Option<Duration> {
        if meta_ams_module_state.registration_state != RegistrationState::Registered {
            return None;
        }

        let registrar_loss = match meta_ams_module_state.registrar_address {
            Some(_) => meta_ams_module_state.heartbeat_received.checked_add(management_information_base.module_loss_imputation_interval()).and_then(|deadline| deadline.checked_add(Duration::from_nanos(1))),
            None => None,
        };
        let heartbeat = meta_ams_module_state.heartbeat_sent.checked_add(management_information_base.module_heartbeat_interval());

        registrar_loss.into_iter().chain(heartbeat).min()
    }

    /// CCSDS 735.1-B-1 - 4.2.7.1.2 Heartbeats
    pub fn next_registrar_expiration<ManagementInformationBase: RegistrarManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, registrar_state: &RegistrarState<'_, ManagementInformationBase::Address>) -> Option<Duration> {
        if registrar_state.status != RegistrarStatus::Running {
            return None;
        }

        let registrar_heartbeat_interval = management_information_base.registrar_heartbeat_interval();
        let registrar_loss_imputation_interval = registrar_heartbeat_interval.saturating_mul(management_information_base.missing_heartbeat_limit());
        let module_loss_imputation_interval = management_information_base.module_loss_imputation_interval();

        let (configuration_server_loss, configuration_server_heartbeat) = match registrar_state.configuration_server_address {
            Some(_) => (
                registrar_state.configuration_server_heartbeat_received.checked_add(registrar_loss_imputation_interval).and_then(|deadline| deadline.checked_add(Duration::from_nanos(1))),
                registrar_state.configuration_server_heartbeat_sent.checked_add(registrar_heartbeat_interval),
            ),
            None => (None, None),
        };

        let module_losses = registrar_state
            .registered_modules
            .iter()
            .flatten()
            .filter_map(|registered_module| registered_module.heartbeat_received.checked_add(module_loss_imputation_interval))
            .filter_map(|deadline| deadline.checked_add(Duration::from_nanos(1)));
        let module_heartbeat = registrar_state.module_heartbeat_sent.checked_add(management_information_base.module_heartbeat_interval());

        configuration_server_loss.into_iter().chain(configuration_server_heartbeat).chain(module_losses).chain(module_heartbeat).min()
    }

    /// CCSDS 735.1-B-1 - 4.2.7.1.1 Heartbeats
    pub fn next_configuration_server_expiration<ManagementInformationBase: ConfigurationServerManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, configuration_server_state: &ConfigurationServerState<'_, ManagementInformationBase::Address>) -> Option<Duration> {
        if configuration_server_state.status != ConfigurationServerStatus::Running {
            return None;
        }

        let registrar_heartbeat_interval = management_information_base.registrar_heartbeat_interval();
        let registrar_loss_imputation_interval = registrar_heartbeat_interval.saturating_mul(management_information_base.missing_heartbeat_limit());

        let registrar_losses = configuration_server_state
            .noted_registrars
            .iter()
            .flatten()
            .filter_map(|noted_registrar| noted_registrar.heartbeat_received.checked_add(registrar_loss_imputation_interval))
            .filter_map(|deadline| deadline.checked_add(Duration::from_nanos(1)));
        let heartbeat = configuration_server_state.heartbeat_sent.checked_add(registrar_heartbeat_interval);

        registrar_losses.chain(heartbeat).min()
    }

    /// CCSDS 735.1-B-1 - 4.2.7.2 Heartbeats
    pub fn receive_module_heartbeat<Address>(&self, meta_ams_module_state: &mut MetaAmsModuleState<'_, Address>, now: Duration) {
        meta_ams_module_state.heartbeat_received = now;
    }

    /// CCSDS 735.1-B-1 - 4.2.7.2 Heartbeats
    pub fn receive_registrar_heartbeat<Address>(&self, registrar_state: &mut RegistrarState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, now: Duration) {
        let meta_ams_header = &meta_ams_message.meta_ams_header;

        if meta_ams_header.senders_venture_number == 0 && meta_ams_header.senders_role_number == 0 {
            registrar_state.configuration_server_heartbeat_received = now;

            return;
        }

        if meta_ams_header.senders_venture_number != registrar_state.venture_number || meta_ams_header.senders_unit_number != registrar_state.unit_number || meta_ams_header.senders_role_number == 0 {
            return;
        }

        let module_number = match u8::try_from(meta_ams_header.reference) {
            Ok(module_number) => module_number,
            Err(_) => return,
        };

        if let Some(registered_module_index) = registrar_state.registered_module_index(module_number)
            && let Some(registered_module) = &mut registrar_state.registered_modules[registered_module_index]
        {
            registered_module.heartbeat_received = now;
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.7.2 Heartbeats
    pub fn receive_configuration_server_heartbeat<Address>(&self, configuration_server_state: &mut ConfigurationServerState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, now: Duration) {
        let meta_ams_header = &meta_ams_message.meta_ams_header;

        if let Some(noted_registrar_index) = configuration_server_state.noted_registrar_index(meta_ams_header.senders_venture_number, meta_ams_header.senders_unit_number)
            && let Some(noted_registrar) = &mut configuration_server_state.noted_registrars[noted_registrar_index]
        {
            noted_registrar.heartbeat_received = now;
        }
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::MetaAmsIndication;
    use crate::function::configuration_server_state::ConfigurationServerStatus;
    use crate::function::configuration_server_state::NotedCellRegistrar;
    use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
    use crate::function::heartbeat_procedure::heartbeat_procedure::HeartbeatOutcome;
    use crate::function::heartbeat_procedure::heartbeat_procedure::HeartbeatProcedure;
    use crate::function::meta_ams_module_state::RegistrationState;
    use crate::function::registrar_state::NotedRegistrar;
    use crate::function::registrar_state::RegistrarStatus;
    use crate::function::test::ModulePools;
    use crate::function::test::TEST_META_AMS_CONFIGURATION;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestMessage;
    use crate::function::test::TestOutbox;
    use crate::function::test::TestRegistrarPools;
    use crate::function::test::VENTURE_NUMBER;
    use crate::function::test::indications;
    use crate::function::test::registered_module;
    use crate::function::test::transmission_count;
    use crate::function::test::transmitted;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;

    #[test]
    fn beats_module_heartbeats() {
        let procedure = HeartbeatProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (module_state, mut meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        assert_eq!(procedure.beat_module(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::from_secs(19), &mut outbox), Ok(HeartbeatOutcome::NotDue));
        assert_eq!(procedure.beat_module(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::from_secs(20), &mut outbox), Ok(HeartbeatOutcome::Sent));

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 20);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::Heartbeat);
        assert_eq!(meta_ams_message.meta_ams_header.reference, 1);

        procedure.receive_module_heartbeat(&mut meta_ams_module_state, Duration::from_secs(30));

        assert_eq!(procedure.beat_module(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::from_secs(90), &mut outbox), Ok(HeartbeatOutcome::Sent));
        assert_eq!(meta_ams_module_state.registrar_address, Some(20));
        assert_eq!(procedure.beat_module(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::from_secs(91), &mut outbox), Ok(HeartbeatOutcome::NotDue));
        assert_eq!(meta_ams_module_state.registrar_address, None);
        assert_eq!(procedure.beat_module(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::from_secs(110), &mut outbox), Ok(HeartbeatOutcome::Reconnect));
    }

    #[test]
    fn beats_registrar_heartbeats_and_imputes_module_termination() {
        let procedure = HeartbeatProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let mut registrar_state = registrar_pools.registrar_state();
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        registrar_state.configuration_server_address = Some(10);
        registrar_state.registered_modules[0] = registered_module(1);
        registrar_state.registered_modules[1] = registered_module(2);
        registrar_state.noted_registrars[0] = Some(NotedRegistrar { unit_number: 1, address: 40 });

        assert_eq!(procedure.beat_registrar(&TestManagementInformationBase, &mut registrar_state, Duration::from_secs(9), &mut outbox), Ok(HeartbeatOutcome::NotDue));
        assert_eq!(transmission_count(&outbox), 0);
        assert_eq!(procedure.beat_registrar(&TestManagementInformationBase, &mut registrar_state, Duration::from_secs(10), &mut outbox), Ok(HeartbeatOutcome::Sent));
        assert_eq!(transmitted(&outbox, 0).0, 10);

        outbox.clear();

        let module_heartbeat = TestMessage::new(MetaAmsProtocolDataUnitType::Heartbeat, VENTURE_NUMBER, 0, 3, 2, &[]);
        let configuration_server_heartbeat = TestMessage::new(MetaAmsProtocolDataUnitType::Heartbeat, 0, 0, 0, 0, &[]);

        procedure.receive_registrar_heartbeat(&mut registrar_state, &module_heartbeat.message(), Duration::from_secs(20));
        procedure.receive_registrar_heartbeat(&mut registrar_state, &configuration_server_heartbeat.message(), Duration::from_secs(40));

        assert_eq!(registrar_state.registered_modules[1].as_ref().unwrap().heartbeat_received, Duration::from_secs(20));
        assert_eq!(registrar_state.configuration_server_heartbeat_received, Duration::from_secs(40));
        assert_eq!(procedure.beat_registrar(&TestManagementInformationBase, &mut registrar_state, Duration::from_secs(61), &mut outbox), Ok(HeartbeatOutcome::Sent));
        assert_eq!(registrar_state.registered_module_index(1), None);
        assert_eq!(registrar_state.registered_module_index(2), Some(1));

        let (address, meta_ams_message) = transmitted(&outbox, 1);

        assert_eq!(address, 21);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::YouAreDead);

        let (address, meta_ams_message) = transmitted(&outbox, 2);

        assert_eq!(address, 22);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::IAmStopping);
        assert_eq!(meta_ams_message.meta_ams_header.reference, u32::from(ModuleIdentifier { module_number: 1, unit_number: 0, role_number: 3 }));
        assert_eq!(transmitted(&outbox, 3).0, 40);

        let (address, meta_ams_message) = transmitted(&outbox, 4);

        assert_eq!(address, 22);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::Heartbeat);
        assert_eq!(meta_ams_message.meta_ams_header.reference, 0);

        outbox.clear();

        assert_eq!(procedure.beat_registrar(&TestManagementInformationBase, &mut registrar_state, Duration::from_secs(91), &mut outbox), Ok(HeartbeatOutcome::Initialize));
        assert_eq!(registrar_state.configuration_server_address, None);
    }

    #[test]
    fn beats_configuration_server_heartbeats_and_imputes_registrar_termination() {
        let procedure = HeartbeatProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut noted_registrars = [Some(NotedCellRegistrar { venture_number: VENTURE_NUMBER, unit_number: 0, meta_ams_endpoint_name: [0u8; 63], meta_ams_endpoint_name_length: 0, address: 20, heartbeat_received: Duration::ZERO }), None];
        let mut configuration_server_state = ConfigurationServerState::new(0, &mut noted_registrars, Duration::ZERO);
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        assert_eq!(procedure.beat_configuration_server(&TestManagementInformationBase, &mut configuration_server_state, Duration::from_secs(10), &mut outbox), Ok(HeartbeatOutcome::Sent));
        assert_eq!(transmitted(&outbox, 0).0, 20);

        let registrar_heartbeat = TestMessage::new(MetaAmsProtocolDataUnitType::Heartbeat, VENTURE_NUMBER, 0, 0, 0, &[]);

        procedure.receive_configuration_server_heartbeat(&mut configuration_server_state, &registrar_heartbeat.message(), Duration::from_secs(10));
        outbox.clear();

        assert_eq!(procedure.beat_configuration_server(&TestManagementInformationBase, &mut configuration_server_state, Duration::from_secs(40), &mut outbox), Ok(HeartbeatOutcome::Sent));
        assert_eq!(indications(&outbox).count(), 0);
        assert_eq!(procedure.beat_configuration_server(&TestManagementInformationBase, &mut configuration_server_state, Duration::from_secs(41), &mut outbox), Ok(HeartbeatOutcome::NotDue));
        assert_eq!(configuration_server_state.noted_registrars[0], None);
        assert_eq!(indications(&outbox).next(), Some(&MetaAmsIndication::RestartRegistrar { venture_number: VENTURE_NUMBER, unit_number: 0 }));
    }

    #[test]
    fn reports_module_heartbeat_deadlines() {
        let procedure = HeartbeatProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (_module_state, mut meta_ams_module_state) = module_pools.states(1, Some(20));

        meta_ams_module_state.heartbeat_received = Duration::from_secs(30);
        meta_ams_module_state.heartbeat_sent = Duration::from_secs(5);

        assert_eq!(procedure.next_module_expiration(&TestManagementInformationBase, &meta_ams_module_state), Some(Duration::from_secs(25)));

        meta_ams_module_state.heartbeat_sent = Duration::from_secs(80);

        assert_eq!(procedure.next_module_expiration(&TestManagementInformationBase, &meta_ams_module_state), Some(Duration::from_secs(90) + Duration::from_nanos(1)));

        meta_ams_module_state.registrar_address = None;

        assert_eq!(procedure.next_module_expiration(&TestManagementInformationBase, &meta_ams_module_state), Some(Duration::from_secs(100)));

        meta_ams_module_state.registration_state = RegistrationState::Unregistered;

        assert_eq!(procedure.next_module_expiration(&TestManagementInformationBase, &meta_ams_module_state), None);
    }

    #[test]
    fn reports_registrar_heartbeat_deadlines() {
        let procedure = HeartbeatProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let mut registrar_state = registrar_pools.registrar_state();

        registrar_state.module_heartbeat_sent = Duration::from_secs(100);
        registrar_state.configuration_server_heartbeat_sent = Duration::from_secs(100);
        registrar_state.configuration_server_heartbeat_received = Duration::from_secs(100);

        assert_eq!(procedure.next_registrar_expiration(&TestManagementInformationBase, &registrar_state), Some(Duration::from_secs(120)));

        registrar_state.registered_modules[0] = registered_module(1);

        assert_eq!(procedure.next_registrar_expiration(&TestManagementInformationBase, &registrar_state), Some(Duration::from_secs(60) + Duration::from_nanos(1)));

        registrar_state.registered_modules[0] = None;
        registrar_state.configuration_server_address = Some(10);
        registrar_state.configuration_server_heartbeat_received = Duration::from_secs(80);

        assert_eq!(procedure.next_registrar_expiration(&TestManagementInformationBase, &registrar_state), Some(Duration::from_secs(110)));

        registrar_state.configuration_server_heartbeat_sent = Duration::from_secs(110);

        assert_eq!(procedure.next_registrar_expiration(&TestManagementInformationBase, &registrar_state), Some(Duration::from_secs(110) + Duration::from_nanos(1)));

        registrar_state.status = RegistrarStatus::Initializing;

        assert_eq!(procedure.next_registrar_expiration(&TestManagementInformationBase, &registrar_state), None);
    }

    #[test]
    fn reports_configuration_server_heartbeat_deadlines() {
        let procedure = HeartbeatProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut noted_registrars = [None, None];
        let mut configuration_server_state = ConfigurationServerState::new(0, &mut noted_registrars, Duration::from_secs(50));

        assert_eq!(procedure.next_configuration_server_expiration(&TestManagementInformationBase, &configuration_server_state), Some(Duration::from_secs(60)));

        configuration_server_state.noted_registrars[1] = Some(NotedCellRegistrar { venture_number: VENTURE_NUMBER, unit_number: 1, meta_ams_endpoint_name: [0u8; 63], meta_ams_endpoint_name_length: 0, address: 21, heartbeat_received: Duration::from_secs(20) });

        assert_eq!(procedure.next_configuration_server_expiration(&TestManagementInformationBase, &configuration_server_state), Some(Duration::from_secs(50) + Duration::from_nanos(1)));

        configuration_server_state.status = ConfigurationServerStatus::Stopped;

        assert_eq!(procedure.next_configuration_server_expiration(&TestManagementInformationBase, &configuration_server_state), None);
    }
}
