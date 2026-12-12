pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsMessage;
pub use crate::function::MetaAmsProcedureError;
pub use crate::function::Outbox;

use core::time::Duration;

use crate::function::MetaAmsIndication;
use crate::function::configuration_server_header;
use crate::function::configuration_server_state::NotedCellRegistrar;
use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
use crate::function::copy_supplementary_data;
use crate::function::management_information_base::ConfigurationServerManagementInformationBase;
use crate::function::management_information_base::RegistrarManagementInformationBase;
use crate::function::no_supplementary_data;
use crate::function::registrar_header;
use crate::function::registrar_state::NotedRegistrar;
use crate::function::registrar_state::RegistrarStatus;
use crate::function::registrar_state::registrar_state::RegistrarState;
use crate::function::store_meta_ams_protocol_data_unit;
use crate::function::transmit_meta_ams_protocol_data_unit;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::ENDPOINT_NAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::RefusalReason;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::cell_descriptor::CellDescriptor;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::meta_ams_endpoint_name::MetaAmsEndpointName;

/// CCSDS 735.1-B-1 - 4.2.3 Registrar Initialization
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegistrarInitializationProcedure<'c> {
    pub meta_ams_configuration: MetaAmsConfiguration<'c>,
}

impl<'c> RegistrarInitializationProcedure<'c> {
    /// CCSDS 735.1-B-1 - 4.2.3 Registrar Initialization
    pub fn new(meta_ams_configuration: MetaAmsConfiguration<'c>) -> Self {
        Self { meta_ams_configuration }
    }

    /// CCSDS 735.1-B-1 - 4.2.3.1 Registrar Initialization
    pub fn announce<ManagementInformationBase: RegistrarManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, registrar_state: &RegistrarState<'_, ManagementInformationBase::Address>, address: ManagementInformationBase::Address, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let meta_ams_header = registrar_header(MetaAmsProtocolDataUnitType::AnnounceRegistrar, registrar_state, 0);
        let meta_ams_endpoint_name = registrar_state.meta_ams_endpoint_name;

        transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| MetaAmsEndpointName::encode(meta_ams_endpoint_name, buffer), address, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.3.3 Registrar Initialization
    pub fn receive_rejection<Address, ManagementInformationBaseError>(&self, registrar_state: &mut RegistrarState<'_, Address>, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        if registrar_state.status == RegistrarStatus::Stopped {
            return Ok(());
        }

        registrar_state.status = RegistrarStatus::Stopped;

        outbox.indicate(MetaAmsIndication::CeaseOperations)
    }

    /// CCSDS 735.1-B-1 - 4.2.3.4 Registrar Initialization
    pub fn receive_registrar_noted<Address>(&self, registrar_state: &mut RegistrarState<'_, Address>, source_address: Address, now: Duration) {
        registrar_state.configuration_server_address = Some(source_address);
        registrar_state.interrogation = None;
        registrar_state.status = RegistrarStatus::Running;
        registrar_state.configuration_server_contact = Some(now);
        registrar_state.configuration_server_heartbeat_received = now;
        registrar_state.configuration_server_heartbeat_sent = now;
    }

    /// CCSDS 735.1-B-1 - 4.2.3.5 Registrar Initialization
    pub fn receive_cell_specification<ManagementInformationBase: RegistrarManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, registrar_state: &mut RegistrarState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let cell_descriptor = match CellDescriptor::new(meta_ams_message.supplementary_data) {
            Ok(cell_descriptor) => cell_descriptor,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        if let Err(supplementary_data_error) = cell_descriptor.validate() {
            return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error));
        }

        let unit_number = cell_descriptor.unit_number();

        if unit_number == registrar_state.unit_number {
            return Ok(());
        }

        let address = match management_information_base.meta_ams_address(cell_descriptor.meta_ams_endpoint_name().meta_ams_endpoint_name()) {
            Some(address) => address,
            None => return Err(MetaAmsProcedureError::InvalidMetaAmsEndpointName),
        };

        let noted_registrar_index = match registrar_state.noted_registrars.iter().position(|entry| matches!(entry, Some(noted_registrar) if noted_registrar.unit_number == unit_number)) {
            Some(noted_registrar_index) => noted_registrar_index,
            None => match registrar_state.noted_registrars.iter().position(|entry| entry.is_none()) {
                Some(noted_registrar_index) => noted_registrar_index,
                None => return Err(MetaAmsProcedureError::PoolFull),
            },
        };

        registrar_state.noted_registrars[noted_registrar_index] = Some(NotedRegistrar { unit_number, address });

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 4.2.3.2 Registrar Initialization
    pub fn note_registrar<ManagementInformationBase: ConfigurationServerManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, configuration_server_state: &mut ConfigurationServerState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let venture_number = meta_ams_message.meta_ams_header.senders_venture_number;
        let unit_number = meta_ams_message.meta_ams_header.senders_unit_number;
        let echo = meta_ams_message.meta_ams_header.reference;

        let meta_ams_endpoint_name = match MetaAmsEndpointName::new(meta_ams_message.supplementary_data) {
            Ok(meta_ams_endpoint_name) => meta_ams_endpoint_name,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        if let Err(supplementary_data_error) = meta_ams_endpoint_name.validate() {
            return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error));
        }

        let meta_ams_endpoint_name = meta_ams_endpoint_name.meta_ams_endpoint_name();

        let address = match management_information_base.meta_ams_address(meta_ams_endpoint_name) {
            Some(address) => address,
            None => return Err(MetaAmsProcedureError::InvalidMetaAmsEndpointName),
        };

        let refusal_reason = if configuration_server_state.noted_registrar_index(venture_number, unit_number).is_some() {
            Some(RefusalReason::DuplicateRegistrar)
        } else if !management_information_base.is_known_cell(venture_number, unit_number) {
            Some(RefusalReason::NoSuchUnit)
        } else {
            None
        };

        if let Some(refusal_reason) = refusal_reason {
            let meta_ams_header = configuration_server_header(MetaAmsProtocolDataUnitType::Rejection, echo);
            let refusal_reason = u8::from(refusal_reason);

            return transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| copy_supplementary_data(&[refusal_reason], buffer), address, outbox);
        }

        let noted_registrar_index = match configuration_server_state.noted_registrars.iter().position(|entry| entry.is_none()) {
            Some(noted_registrar_index) => noted_registrar_index,
            None => return Err(MetaAmsProcedureError::PoolFull),
        };

        let mut noted_meta_ams_endpoint_name = [0u8; ENDPOINT_NAME_LENGTH_MAXIMUM];

        match noted_meta_ams_endpoint_name.get_mut(..meta_ams_endpoint_name.len()) {
            Some(field) => field.copy_from_slice(meta_ams_endpoint_name),
            None => return Err(MetaAmsProcedureError::InvalidMetaAmsEndpointName),
        }

        let meta_ams_header = configuration_server_header(MetaAmsProtocolDataUnitType::RegistrarNoted, echo);

        if let Err(meta_ams_procedure_error) = transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, no_supplementary_data, address.clone(), outbox) {
            return Err(meta_ams_procedure_error);
        }

        let meta_ams_header = configuration_server_header(MetaAmsProtocolDataUnitType::CellSpecification, echo);

        if management_information_base.number_of_cells(venture_number) == 1 {
            if let Err(meta_ams_procedure_error) = transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| CellDescriptor::encode(unit_number, meta_ams_endpoint_name, buffer), address.clone(), outbox) {
                return Err(meta_ams_procedure_error);
            }
        } else {
            for noted_registrar in configuration_server_state.noted_registrars.iter().flatten() {
                if noted_registrar.venture_number != venture_number {
                    continue;
                }

                if let Err(meta_ams_procedure_error) = transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| CellDescriptor::encode(noted_registrar.unit_number, noted_registrar.meta_ams_endpoint_name(), buffer), address.clone(), outbox) {
                    return Err(meta_ams_procedure_error);
                }
            }
        }

        let meta_ams_header = configuration_server_header(MetaAmsProtocolDataUnitType::CellSpecification, 0);

        let (message_start, message_end) = match store_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| CellDescriptor::encode(unit_number, meta_ams_endpoint_name, buffer), outbox) {
            Ok(range) => range,
            Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
        };

        for noted_registrar in configuration_server_state.noted_registrars.iter().flatten() {
            if noted_registrar.venture_number == venture_number
                && let Err(meta_ams_procedure_error) = outbox.transmit(noted_registrar.address.clone(), message_start, message_end)
            {
                return Err(meta_ams_procedure_error);
            }
        }

        configuration_server_state.noted_registrars[noted_registrar_index] = Some(NotedCellRegistrar {
            venture_number,
            unit_number,
            meta_ams_endpoint_name: noted_meta_ams_endpoint_name,
            meta_ams_endpoint_name_length: meta_ams_endpoint_name.len(),
            address,
            heartbeat_received: now,
        });

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::MetaAmsIndication;
    use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
    use crate::function::registrar_initialization_procedure::registrar_initialization_procedure::RegistrarInitializationProcedure;
    use crate::function::registrar_state::NotedRegistrar;
    use crate::function::registrar_state::RegistrarStatus;
    use crate::function::test::SINGLE_CELL_VENTURE_NUMBER;
    use crate::function::test::TEST_META_AMS_CONFIGURATION;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestMessage;
    use crate::function::test::TestOutbox;
    use crate::function::test::TestRegistrarPools;
    use crate::function::test::VENTURE_NUMBER;
    use crate::function::test::indications;
    use crate::function::test::transmission_count;
    use crate::function::test::transmitted;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::REFUSAL_REASON_DUPLICATE_REGISTRAR;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::REFUSAL_REASON_NO_SUCH_UNIT;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::cell_descriptor::CellDescriptor;

    fn cell_specification(unit_number: u16, meta_ams_endpoint_name: &[u8]) -> TestMessage {
        let mut cell_descriptor = [0u8; 32];
        let cell_descriptor_length = CellDescriptor::encode(unit_number, meta_ams_endpoint_name, &mut cell_descriptor).unwrap();

        TestMessage::new(MetaAmsProtocolDataUnitType::CellSpecification, 0, 0, 0, 0, &cell_descriptor[..cell_descriptor_length])
    }

    #[test]
    fn announces_registrar() {
        let procedure = RegistrarInitializationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let registrar_state = registrar_pools.registrar_state();
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        assert_eq!(procedure.announce(&TestManagementInformationBase, &registrar_state, 10, Duration::ZERO, &mut outbox), Ok(()));

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 10);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::AnnounceRegistrar);
        assert_eq!(meta_ams_message.meta_ams_header.senders_venture_number, VENTURE_NUMBER);
        assert_eq!(meta_ams_message.meta_ams_header.senders_role_number, 0);
        assert_eq!(meta_ams_message.supplementary_data, b"host:20\0");
    }

    #[test]
    fn handles_configuration_server_responses() {
        let procedure = RegistrarInitializationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let mut registrar_state = registrar_pools.registrar_state();
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        registrar_state.status = RegistrarStatus::Initializing;
        procedure.receive_registrar_noted(&mut registrar_state, 10, Duration::from_secs(3));

        assert_eq!(registrar_state.status, RegistrarStatus::Running);
        assert_eq!(registrar_state.configuration_server_address, Some(10));
        assert_eq!(registrar_state.configuration_server_contact, Some(Duration::from_secs(3)));

        assert_eq!(procedure.receive_cell_specification(&TestManagementInformationBase, &mut registrar_state, &cell_specification(0, b"host:20").message()), Ok(()));
        assert_eq!(registrar_state.noted_registrars[0], None);
        assert_eq!(procedure.receive_cell_specification(&TestManagementInformationBase, &mut registrar_state, &cell_specification(1, b"host:40").message()), Ok(()));
        assert_eq!(procedure.receive_cell_specification(&TestManagementInformationBase, &mut registrar_state, &cell_specification(1, b"host:41").message()), Ok(()));
        assert_eq!(registrar_state.noted_registrars[0], Some(NotedRegistrar { unit_number: 1, address: 41 }));
        assert_eq!(registrar_state.noted_registrars[1], None);

        assert_eq!(procedure.receive_rejection::<u32, ()>(&mut registrar_state, &mut outbox), Ok(()));
        assert_eq!(registrar_state.status, RegistrarStatus::Stopped);
        assert_eq!(indications(&outbox).next(), Some(&MetaAmsIndication::CeaseOperations));
    }

    #[test]
    fn notes_registrars_and_distributes_cell_specifications() {
        let procedure = RegistrarInitializationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut noted_registrars = [const { None }; 2];
        let mut configuration_server_state = ConfigurationServerState::new(0, &mut noted_registrars, Duration::ZERO);
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let first_announcement = TestMessage::new(MetaAmsProtocolDataUnitType::AnnounceRegistrar, VENTURE_NUMBER, 0, 0, 0, b"host:20\0");

        assert_eq!(procedure.note_registrar(&TestManagementInformationBase, &mut configuration_server_state, &first_announcement.message(), Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 1);
        assert_eq!(transmitted(&outbox, 0).1.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::RegistrarNoted);

        outbox.clear();

        let second_announcement = TestMessage::new(MetaAmsProtocolDataUnitType::AnnounceRegistrar, VENTURE_NUMBER, 1, 0, 0, b"host:40\0");

        assert_eq!(procedure.note_registrar(&TestManagementInformationBase, &mut configuration_server_state, &second_announcement.message(), Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 3);

        let (address, meta_ams_message) = transmitted(&outbox, 1);

        assert_eq!(address, 40);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::CellSpecification);
        assert_eq!(CellDescriptor::new(meta_ams_message.supplementary_data).unwrap().unit_number(), 0);

        let (address, meta_ams_message) = transmitted(&outbox, 2);

        assert_eq!(address, 20);
        assert_eq!(CellDescriptor::new(meta_ams_message.supplementary_data).unwrap().unit_number(), 1);
        assert_eq!(configuration_server_state.noted_registrar_index(VENTURE_NUMBER, 1), Some(1));
    }

    #[test]
    fn rejects_duplicate_and_unknown_cells() {
        let procedure = RegistrarInitializationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut noted_registrars = [const { None }; 2];
        let mut configuration_server_state = ConfigurationServerState::new(0, &mut noted_registrars, Duration::ZERO);
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let announcement = TestMessage::new(MetaAmsProtocolDataUnitType::AnnounceRegistrar, VENTURE_NUMBER, 0, 0, 0, b"host:20\0");

        assert_eq!(procedure.note_registrar(&TestManagementInformationBase, &mut configuration_server_state, &announcement.message(), Duration::ZERO, &mut outbox), Ok(()));

        outbox.clear();

        assert_eq!(procedure.note_registrar(&TestManagementInformationBase, &mut configuration_server_state, &announcement.message(), Duration::ZERO, &mut outbox), Ok(()));

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 20);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::Rejection);
        assert_eq!(meta_ams_message.supplementary_data, &[REFUSAL_REASON_DUPLICATE_REGISTRAR]);

        outbox.clear();

        let announcement = TestMessage::new(MetaAmsProtocolDataUnitType::AnnounceRegistrar, VENTURE_NUMBER, 2, 0, 0, b"host:40\0");

        assert_eq!(procedure.note_registrar(&TestManagementInformationBase, &mut configuration_server_state, &announcement.message(), Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(transmitted(&outbox, 0).1.supplementary_data, &[REFUSAL_REASON_NO_SUCH_UNIT]);
    }

    #[test]
    fn specifies_own_cell_in_single_cell_message_space() {
        let procedure = RegistrarInitializationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut noted_registrars = [const { None }; 2];
        let mut configuration_server_state = ConfigurationServerState::new(0, &mut noted_registrars, Duration::ZERO);
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let announcement = TestMessage::new(MetaAmsProtocolDataUnitType::AnnounceRegistrar, SINGLE_CELL_VENTURE_NUMBER, 0, 0, 7, b"host:20\0");

        assert_eq!(procedure.note_registrar(&TestManagementInformationBase, &mut configuration_server_state, &announcement.message(), Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 2);

        let (_, meta_ams_message) = transmitted(&outbox, 1);

        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::CellSpecification);
        assert_eq!(meta_ams_message.meta_ams_header.reference, 7);
        assert_eq!(CellDescriptor::new(meta_ams_message.supplementary_data).unwrap().unit_number(), 0);
    }
}
