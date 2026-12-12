pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsMessage;
pub use crate::function::MetaAmsProcedureError;
pub use crate::function::Outbox;

use core::time::Duration;

use crate::function::MetaAmsIndication;
use crate::function::encode_module_status_structure;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::management_information_base::RegistrarManagementInformationBase;
use crate::function::meta_ams_module_state::RegistrationState;
use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
use crate::function::module_header;
use crate::function::module_state::module_state::ModuleState;
use crate::function::no_supplementary_data;
use crate::function::registrar_header;
use crate::function::registrar_state::RegisteredModule;
use crate::function::registrar_state::RegistrarStatus;
use crate::function::registrar_state::registrar_state::RegistrarState;
use crate::function::transmit_meta_ams_protocol_data_unit;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::NUMBER_OF_MODULES_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::reconnect_structure::ReconnectStructure;
use crate::service::asynchronous_message_service::module_is_dead_indication::ModuleIsDeadIndication;

/// CCSDS 735.1-B-1 - 4.2.8 Reconnection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReconnectionProcedure<'c> {
    pub meta_ams_configuration: MetaAmsConfiguration<'c>,
}

impl<'c> ReconnectionProcedure<'c> {
    /// CCSDS 735.1-B-1 - 4.2.8 Reconnection
    pub fn new(meta_ams_configuration: MetaAmsConfiguration<'c>) -> Self {
        Self { meta_ams_configuration }
    }

    /// CCSDS 735.1-B-1 - 4.2.8.1 Reconnection
    pub fn reconnect<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &mut MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &ModuleState<'_, ManagementInformationBase::Address>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let registrar_address = match meta_ams_module_state.registrar_address.clone() {
            Some(registrar_address) => registrar_address,
            None => return self.terminate(meta_ams_module_state),
        };

        let query_number = meta_ams_module_state.next_query_number();
        let meta_ams_header = module_header(MetaAmsProtocolDataUnitType::Reconnect, meta_ams_module_state, module_state, query_number);
        let contact_summary = meta_ams_module_state.contact_summary();

        if let Err(meta_ams_procedure_error) = transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| encode_reconnect_structure(module_state, contact_summary, buffer), registrar_address, outbox) {
            return Err(meta_ams_procedure_error);
        }

        meta_ams_module_state.registration_state = RegistrationState::AwaitingReconnection { query_number };

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 4.2.8.1 Reconnection
    pub fn terminate<Address, ManagementInformationBaseError>(&self, meta_ams_module_state: &mut MetaAmsModuleState<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        meta_ams_module_state.registration_state = RegistrationState::Registered;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 4.2.8.2 Reconnection
    pub fn respond<ManagementInformationBase: RegistrarManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, registrar_state: &mut RegistrarState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let meta_ams_header = &meta_ams_message.meta_ams_header;

        if registrar_state.status != RegistrarStatus::Running || meta_ams_header.senders_venture_number != registrar_state.venture_number || meta_ams_header.senders_unit_number != registrar_state.unit_number {
            return Ok(());
        }

        let reconnect_structure = match ReconnectStructure::new(meta_ams_message.supplementary_data) {
            Ok(reconnect_structure) => reconnect_structure,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        if let Err(supplementary_data_error) = reconnect_structure.validate() {
            return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error));
        }

        let module_status_structure = reconnect_structure.module_status_structure();
        let module_number = module_status_structure.module_number();

        let address = match management_information_base.meta_ams_address(module_status_structure.contact_summary().meta_ams_endpoint_name().meta_ams_endpoint_name()) {
            Some(address) => address,
            None => return Err(MetaAmsProcedureError::InvalidMetaAmsEndpointName),
        };

        let census_expired = match registrar_state.configuration_server_contact {
            Some(configuration_server_contact) => now.saturating_sub(configuration_server_contact) > management_information_base.module_loss_imputation_interval(),
            None => false,
        };

        let census_inconsistent = match &registrar_state.reconnect_census {
            Some(reconnect_census) => !reconnect_census[usize::from(module_number)],
            None => false,
        };

        let duplicate = registrar_state.reconnected_modules[usize::from(module_number)] || registrar_state.registered_module_index(module_number).is_some();
        let registered_module_index = registrar_state.registered_modules.iter().position(|entry| entry.is_none());

        let registered_module_index = match registered_module_index {
            Some(registered_module_index) if !census_expired && !census_inconsistent && !duplicate => registered_module_index,
            _ => {
                let you_are_dead_header = registrar_header(MetaAmsProtocolDataUnitType::YouAreDead, registrar_state, 0);

                return transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &you_are_dead_header, now, no_supplementary_data, address, outbox);
            },
        };

        if registrar_state.reconnect_census.is_none() {
            let mut reconnect_census = [false; 256];

            for census_module_number in reconnect_structure.module_list().module_numbers() {
                reconnect_census[usize::from(*census_module_number)] = true;
            }

            registrar_state.reconnect_census = Some(reconnect_census);
        }

        registrar_state.reconnected_modules[usize::from(module_number)] = true;
        registrar_state.registered_modules[registered_module_index] = Some(RegisteredModule {
            module_number,
            role_number: module_status_structure.role_number(),
            address: address.clone(),
            heartbeat_received: now,
        });

        let reconnected_header = registrar_header(MetaAmsProtocolDataUnitType::Reconnected, registrar_state, meta_ams_header.reference);

        transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &reconnected_header, now, no_supplementary_data, address, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.8.3 Reconnection
    pub fn receive_you_are_dead<Address, ManagementInformationBaseError>(&self, meta_ams_module_state: &mut MetaAmsModuleState<'_, Address>, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        if meta_ams_module_state.registration_state == RegistrationState::Stopped {
            return Ok(());
        }

        meta_ams_module_state.registration_state = RegistrationState::Stopped;

        outbox.indicate(MetaAmsIndication::ModuleIsDeadIndication(ModuleIsDeadIndication))
    }

    /// CCSDS 735.1-B-1 - 4.2.8.4 Reconnection
    pub fn receive_reconnected<Address>(&self, meta_ams_module_state: &mut MetaAmsModuleState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, now: Duration) {
        if let RegistrationState::AwaitingReconnection { query_number } = meta_ams_module_state.registration_state
            && query_number == meta_ams_message.meta_ams_header.reference
        {
            meta_ams_module_state.registration_state = RegistrationState::Registered;
            meta_ams_module_state.heartbeat_received = now;
        }
    }
}

/// CCSDS 735.1-B-1 - 5.1.5.19 Reconnect Structure
fn encode_reconnect_structure<Address>(module_state: &ModuleState<'_, Address>, contact_summary: &[u8], buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
    let module_list_start = match encode_module_status_structure(module_state, contact_summary, buffer) {
        Ok(module_status_structure_length) => module_status_structure_length,
        Err(supplementary_data_error) => return Err(supplementary_data_error),
    };

    let module_numbers_start = module_list_start + NUMBER_OF_MODULES_LENGTH;
    let mut module_numbers_end = module_numbers_start;
    let mut number_of_modules = 0u8;

    for module_number in core::iter::once(module_state.module_number).chain(module_state.noted_modules.iter().flatten().filter(|noted_module| noted_module.unit_number == module_state.unit_number).map(|noted_module| noted_module.module_number)) {
        match buffer.get_mut(module_numbers_end) {
            Some(octet) => *octet = module_number,
            None => return Err(SupplementaryDataError::InvalidLength),
        }

        module_numbers_end += 1;

        number_of_modules = match number_of_modules.checked_add(1) {
            Some(number_of_modules) => number_of_modules,
            None => return Err(SupplementaryDataError::InvalidNumberOfEntries),
        };
    }

    match buffer.get_mut(module_list_start) {
        Some(octet) => *octet = number_of_modules,
        None => return Err(SupplementaryDataError::InvalidLength),
    }

    Ok(module_numbers_end)
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::MetaAmsIndication;
    use crate::function::meta_ams_module_state::RegistrationState;
    use crate::function::reconnection_procedure::reconnection_procedure::ReconnectionProcedure;
    use crate::function::reconnection_procedure::reconnection_procedure::encode_reconnect_structure;
    use crate::function::test::ModulePools;
    use crate::function::test::TEST_META_AMS_CONFIGURATION;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestMessage;
    use crate::function::test::TestOutbox;
    use crate::function::test::TestRegistrarPools;
    use crate::function::test::VENTURE_NUMBER;
    use crate::function::test::indications;
    use crate::function::test::noted_module;
    use crate::function::test::registered_module;
    use crate::function::test::transmitted;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::reconnect_structure::ReconnectStructure;
    use crate::service::asynchronous_message_service::module_is_dead_indication::ModuleIsDeadIndication;

    fn reconnect(module_number: u8, census: &[u8]) -> TestMessage {
        let mut module_pools = ModulePools::new();
        let (module_state, meta_ams_module_state) = module_pools.states(module_number, Some(20));

        for (index, census_module_number) in census.iter().enumerate() {
            module_state.noted_modules[index] = Some(noted_module(0, *census_module_number, 3));
        }

        let mut reconnect_structure = [0u8; 128];
        let reconnect_structure_length = encode_reconnect_structure(&module_state, meta_ams_module_state.contact_summary(), &mut reconnect_structure).unwrap();

        TestMessage::new(MetaAmsProtocolDataUnitType::Reconnect, VENTURE_NUMBER, 0, 3, 7, &reconnect_structure[..reconnect_structure_length])
    }

    #[test]
    fn reconnects_to_registrar() {
        let procedure = ReconnectionProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (module_state, mut meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        module_state.noted_modules[0] = Some(noted_module(0, 2, 3));
        module_state.noted_modules[1] = Some(noted_module(1, 3, 3));
        meta_ams_module_state.registration_state = RegistrationState::Reconnecting;

        assert_eq!(procedure.reconnect(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::AwaitingReconnection { query_number: 1 });

        let (address, meta_ams_message) = transmitted(&outbox, 0);
        let reconnect_structure = ReconnectStructure::new(meta_ams_message.supplementary_data).unwrap();

        assert_eq!(address, 20);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::Reconnect);
        assert_eq!(reconnect_structure.validate(), Ok(()));
        assert_eq!(reconnect_structure.module_status_structure().module_number(), 1);
        assert_eq!(reconnect_structure.module_list().module_numbers(), &[1, 2]);

        let reconnected = TestMessage::new(MetaAmsProtocolDataUnitType::Reconnected, VENTURE_NUMBER, 0, 0, 2, &[]);

        procedure.receive_reconnected(&mut meta_ams_module_state, &reconnected.message(), Duration::from_secs(3));

        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::AwaitingReconnection { query_number: 1 });

        let reconnected = TestMessage::new(MetaAmsProtocolDataUnitType::Reconnected, VENTURE_NUMBER, 0, 0, 1, &[]);

        procedure.receive_reconnected(&mut meta_ams_module_state, &reconnected.message(), Duration::from_secs(3));

        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::Registered);
        assert_eq!(meta_ams_module_state.heartbeat_received, Duration::from_secs(3));

        meta_ams_module_state.registration_state = RegistrationState::Reconnecting;
        meta_ams_module_state.registrar_address = None;

        assert_eq!(procedure.reconnect(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::Registered);
    }

    #[test]
    fn responds_to_reconnect() {
        let procedure = ReconnectionProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let mut registrar_state = registrar_pools.registrar_state();
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        registrar_state.configuration_server_contact = Some(Duration::ZERO);

        assert_eq!(procedure.respond(&TestManagementInformationBase, &mut registrar_state, &reconnect(1, &[2]).message(), Duration::from_secs(10), &mut outbox), Ok(()));

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 21);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::Reconnected);
        assert_eq!(meta_ams_message.meta_ams_header.reference, 7);
        assert_eq!(registrar_state.registered_module_index(1), Some(0));

        outbox.clear();

        assert_eq!(procedure.respond(&TestManagementInformationBase, &mut registrar_state, &reconnect(1, &[2]).message(), Duration::from_secs(10), &mut outbox), Ok(()));
        assert_eq!(transmitted(&outbox, 0).1.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::YouAreDead);

        outbox.clear();

        assert_eq!(procedure.respond(&TestManagementInformationBase, &mut registrar_state, &reconnect(3, &[1]).message(), Duration::from_secs(10), &mut outbox), Ok(()));
        assert_eq!(transmitted(&outbox, 0).1.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::YouAreDead);

        outbox.clear();

        assert_eq!(procedure.respond(&TestManagementInformationBase, &mut registrar_state, &reconnect(2, &[1]).message(), Duration::from_secs(61), &mut outbox), Ok(()));
        assert_eq!(transmitted(&outbox, 0).1.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::YouAreDead);

        outbox.clear();
        registrar_state.registered_modules[1] = registered_module(4);

        assert_eq!(procedure.respond(&TestManagementInformationBase, &mut registrar_state, &reconnect(2, &[1]).message(), Duration::from_secs(10), &mut outbox), Ok(()));
        assert_eq!(transmitted(&outbox, 0).1.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::Reconnected);
    }

    #[test]
    fn ceases_on_you_are_dead() {
        let procedure = ReconnectionProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (_, mut meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        assert_eq!(procedure.receive_you_are_dead::<u32, ()>(&mut meta_ams_module_state, &mut outbox), Ok(()));
        assert_eq!(procedure.receive_you_are_dead::<u32, ()>(&mut meta_ams_module_state, &mut outbox), Ok(()));
        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::Stopped);
        assert_eq!(indications(&outbox).count(), 1);
        assert_eq!(indications(&outbox).next(), Some(&MetaAmsIndication::ModuleIsDeadIndication(ModuleIsDeadIndication)));
    }
}
