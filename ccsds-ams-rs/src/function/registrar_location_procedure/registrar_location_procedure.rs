pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsMessage;
pub use crate::function::MetaAmsProcedureError;
pub use crate::function::Outbox;

use core::time::Duration;

use crate::function::configuration_server_header;
use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
use crate::function::management_information_base::ConfigurationServerManagementInformationBase;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
use crate::function::module_header;
use crate::function::module_state::module_state::ModuleState;
use crate::function::no_supplementary_data;
use crate::function::transmit_meta_ams_protocol_data_unit;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::cell_descriptor::CellDescriptor;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::contact_summary::ContactSummary;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::meta_ams_endpoint_name::MetaAmsEndpointName;

/// CCSDS 735.1-B-1 - 4.2.4 Registrar Location
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrarLocation {
    Succeeded,
    Failed,
}

/// CCSDS 735.1-B-1 - 4.2.4 Registrar Location
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegistrarLocationProcedure<'c> {
    pub meta_ams_configuration: MetaAmsConfiguration<'c>,
}

impl<'c> RegistrarLocationProcedure<'c> {
    /// CCSDS 735.1-B-1 - 4.2.4 Registrar Location
    pub fn new(meta_ams_configuration: MetaAmsConfiguration<'c>) -> Self {
        Self { meta_ams_configuration }
    }

    /// CCSDS 735.1-B-1 - 4.2.4.2.1 Registrar Location
    #[allow(clippy::too_many_arguments)]
    pub fn query<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &ModuleState<'_, ManagementInformationBase::Address>, address: ManagementInformationBase::Address, query_number: u32, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let contact_summary = match ContactSummary::new(meta_ams_module_state.contact_summary()) {
            Ok(contact_summary) => contact_summary,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        let meta_ams_endpoint_name = contact_summary.meta_ams_endpoint_name().meta_ams_endpoint_name();
        let meta_ams_header = module_header(MetaAmsProtocolDataUnitType::RegistrarQuery, meta_ams_module_state, module_state, query_number);

        transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| MetaAmsEndpointName::encode(meta_ams_endpoint_name, buffer), address, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.4.2.2 Registrar Location
    pub fn respond<ManagementInformationBase: ConfigurationServerManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, configuration_server_state: &ConfigurationServerState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let meta_ams_endpoint_name = match MetaAmsEndpointName::new(meta_ams_message.supplementary_data) {
            Ok(meta_ams_endpoint_name) => meta_ams_endpoint_name,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        if let Err(supplementary_data_error) = meta_ams_endpoint_name.validate() {
            return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error));
        }

        let address = match management_information_base.meta_ams_address(meta_ams_endpoint_name.meta_ams_endpoint_name()) {
            Some(address) => address,
            None => return Err(MetaAmsProcedureError::InvalidMetaAmsEndpointName),
        };

        let echo = meta_ams_message.meta_ams_header.reference;

        let noted_registrar = match configuration_server_state.noted_registrar_index(meta_ams_message.meta_ams_header.senders_venture_number, meta_ams_message.meta_ams_header.senders_unit_number) {
            Some(noted_registrar_index) => configuration_server_state.noted_registrars[noted_registrar_index].as_ref(),
            None => None,
        };

        match noted_registrar {
            Some(noted_registrar) => {
                let meta_ams_header = configuration_server_header(MetaAmsProtocolDataUnitType::CellSpecification, echo);

                transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| CellDescriptor::encode(noted_registrar.unit_number, noted_registrar.meta_ams_endpoint_name(), buffer), address, outbox)
            },
            None => {
                let meta_ams_header = configuration_server_header(MetaAmsProtocolDataUnitType::RegistrarUnknown, echo);

                transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, no_supplementary_data, address, outbox)
            },
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.4.2.3 Registrar Location
    pub fn receive_cell_specification<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &mut MetaAmsModuleState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, source_address: ManagementInformationBase::Address) -> Result<Option<RegistrarLocation>, MetaAmsProcedureError<ManagementInformationBase::Error>> {
        if !matches!(&meta_ams_module_state.interrogation, Some(interrogation) if interrogation.query_number == meta_ams_message.meta_ams_header.reference) {
            return Ok(None);
        }

        let cell_descriptor = match CellDescriptor::new(meta_ams_message.supplementary_data) {
            Ok(cell_descriptor) => cell_descriptor,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        if let Err(supplementary_data_error) = cell_descriptor.validate() {
            return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error));
        }

        let registrar_address = match management_information_base.meta_ams_address(cell_descriptor.meta_ams_endpoint_name().meta_ams_endpoint_name()) {
            Some(registrar_address) => registrar_address,
            None => return Err(MetaAmsProcedureError::InvalidMetaAmsEndpointName),
        };

        meta_ams_module_state.registrar_address = Some(registrar_address);
        meta_ams_module_state.configuration_server_address = Some(source_address);
        meta_ams_module_state.interrogation = None;

        Ok(Some(RegistrarLocation::Succeeded))
    }

    /// CCSDS 735.1-B-1 - 4.2.4.2.4 Registrar Location
    pub fn receive_registrar_unknown<Address>(&self, meta_ams_module_state: &mut MetaAmsModuleState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, source_address: Address) -> Option<RegistrarLocation> {
        if !matches!(&meta_ams_module_state.interrogation, Some(interrogation) if interrogation.query_number == meta_ams_message.meta_ams_header.reference) {
            return None;
        }

        meta_ams_module_state.configuration_server_address = Some(source_address);
        meta_ams_module_state.interrogation = None;

        Some(RegistrarLocation::Failed)
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::configuration_server_interrogation_procedure::Interrogation;
    use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
    use crate::function::registrar_initialization_procedure::registrar_initialization_procedure::RegistrarInitializationProcedure;
    use crate::function::registrar_location_procedure::registrar_location_procedure::RegistrarLocation;
    use crate::function::registrar_location_procedure::registrar_location_procedure::RegistrarLocationProcedure;
    use crate::function::test::ModulePools;
    use crate::function::test::TEST_META_AMS_CONFIGURATION;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestMessage;
    use crate::function::test::TestOutbox;
    use crate::function::test::VENTURE_NUMBER;
    use crate::function::test::transmitted;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::cell_descriptor::CellDescriptor;

    const INTERROGATION: Interrogation = Interrogation { location_index: 0, deadline: Duration::from_secs(5), query_number: 9 };

    #[test]
    fn queries_configuration_server() {
        let procedure = RegistrarLocationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (module_state, meta_ams_module_state) = module_pools.states(1, None);
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        assert_eq!(procedure.query(&TestManagementInformationBase, &meta_ams_module_state, &module_state, 10, 9, Duration::ZERO, &mut outbox), Ok(()));

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 10);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::RegistrarQuery);
        assert_eq!(meta_ams_message.meta_ams_header.reference, 9);
        assert_eq!(meta_ams_message.supplementary_data, b"host:21\0");
    }

    #[test]
    fn responds_with_cell_specification_or_registrar_unknown() {
        let procedure = RegistrarLocationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut noted_registrars = [const { None }; 2];
        let mut configuration_server_state = ConfigurationServerState::new(0, &mut noted_registrars, Duration::ZERO);
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let registrar_query = TestMessage::new(MetaAmsProtocolDataUnitType::RegistrarQuery, VENTURE_NUMBER, 0, 3, 9, b"host:21\0");

        assert_eq!(procedure.respond(&TestManagementInformationBase, &configuration_server_state, &registrar_query.message(), Duration::ZERO, &mut outbox), Ok(()));

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 21);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::RegistrarUnknown);
        assert_eq!(meta_ams_message.meta_ams_header.reference, 9);

        outbox.clear();

        let announcement = TestMessage::new(MetaAmsProtocolDataUnitType::AnnounceRegistrar, VENTURE_NUMBER, 0, 0, 0, b"host:20\0");

        assert_eq!(RegistrarInitializationProcedure::new(TEST_META_AMS_CONFIGURATION).note_registrar(&TestManagementInformationBase, &mut configuration_server_state, &announcement.message(), Duration::ZERO, &mut outbox), Ok(()));

        outbox.clear();

        assert_eq!(procedure.respond(&TestManagementInformationBase, &configuration_server_state, &registrar_query.message(), Duration::ZERO, &mut outbox), Ok(()));

        let (_, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::CellSpecification);
        assert_eq!(CellDescriptor::new(meta_ams_message.supplementary_data).unwrap().meta_ams_endpoint_name().meta_ams_endpoint_name(), b"host:20");
    }

    #[test]
    fn concludes_registrar_location() {
        let procedure = RegistrarLocationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (_, mut meta_ams_module_state) = module_pools.states(1, None);
        let mut cell_descriptor = [0u8; 16];
        let cell_descriptor_length = CellDescriptor::encode(0, b"host:20", &mut cell_descriptor).unwrap();
        let cell_specification = TestMessage::new(MetaAmsProtocolDataUnitType::CellSpecification, 0, 0, 0, 9, &cell_descriptor[..cell_descriptor_length]);
        let registrar_unknown = TestMessage::new(MetaAmsProtocolDataUnitType::RegistrarUnknown, 0, 0, 0, 9, &[]);

        assert_eq!(procedure.receive_cell_specification(&TestManagementInformationBase, &mut meta_ams_module_state, &cell_specification.message(), 10), Ok(None));
        assert_eq!(procedure.receive_registrar_unknown(&mut meta_ams_module_state, &registrar_unknown.message(), 10), None);

        meta_ams_module_state.interrogation = Some(Interrogation { query_number: 8, ..INTERROGATION });

        assert_eq!(procedure.receive_cell_specification(&TestManagementInformationBase, &mut meta_ams_module_state, &cell_specification.message(), 10), Ok(None));

        meta_ams_module_state.interrogation = Some(INTERROGATION);

        assert_eq!(procedure.receive_cell_specification(&TestManagementInformationBase, &mut meta_ams_module_state, &cell_specification.message(), 11), Ok(Some(RegistrarLocation::Succeeded)));
        assert_eq!(meta_ams_module_state.registrar_address, Some(20));
        assert_eq!(meta_ams_module_state.configuration_server_address, Some(11));
        assert_eq!(meta_ams_module_state.interrogation, None);

        meta_ams_module_state.interrogation = Some(INTERROGATION);

        assert_eq!(procedure.receive_registrar_unknown(&mut meta_ams_module_state, &registrar_unknown.message(), 10), Some(RegistrarLocation::Failed));
        assert_eq!(meta_ams_module_state.interrogation, None);
    }
}
