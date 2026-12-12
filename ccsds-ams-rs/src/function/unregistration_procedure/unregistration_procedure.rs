pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsMessage;
pub use crate::function::MetaAmsProcedureError;
pub use crate::function::Outbox;

use core::time::Duration;

use crate::function::MetaAmsIndication;
use crate::function::MetaAmsSource;
use crate::function::forget_module;
use crate::function::forward_meta_ams_protocol_data_unit;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::meta_ams_module_state::RegistrationState;
use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
use crate::function::meta_ams_source;
use crate::function::module_header;
use crate::function::module_state::module_state::ModuleState;
use crate::function::no_supplementary_data;
use crate::function::own_module_identifier;
use crate::function::registrar_state::registrar_state::RegistrarState;
use crate::function::transmit_meta_ams_protocol_data_unit;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
use crate::service::asynchronous_message_service::module_is_dead_indication::ModuleIsDeadIndication;

/// CCSDS 735.1-B-1 - 4.2.6 Unregistration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnregistrationProcedure<'c> {
    pub meta_ams_configuration: MetaAmsConfiguration<'c>,
}

impl<'c> UnregistrationProcedure<'c> {
    /// CCSDS 735.1-B-1 - 4.2.6 Unregistration
    pub fn new(meta_ams_configuration: MetaAmsConfiguration<'c>) -> Self {
        Self { meta_ams_configuration }
    }

    /// CCSDS 735.1-B-1 - 4.2.6.1 Unregistration
    pub fn unregister<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &mut MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &ModuleState<'_, ManagementInformationBase::Address>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let result = match meta_ams_module_state.registrar_address.clone() {
            Some(registrar_address) => {
                let meta_ams_header = module_header(MetaAmsProtocolDataUnitType::IAmStopping, meta_ams_module_state, module_state, u32::from(own_module_identifier(module_state)));

                transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, no_supplementary_data, registrar_address, outbox)
            },
            None => outbox.indicate(MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::RegistrarLocationFailed))),
        };

        meta_ams_module_state.registration_state = RegistrationState::Stopped;

        result
    }

    /// CCSDS 735.1-B-1 - 4.2.6.2 Unregistration
    pub fn forward<Address: Clone, ManagementInformationBaseError>(&self, registrar_state: &mut RegistrarState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        match meta_ams_source(registrar_state, &meta_ams_message.meta_ams_header) {
            MetaAmsSource::Member(module_number) => {
                if let Some(registered_module_index) = registrar_state.registered_module_index(module_number) {
                    registrar_state.registered_modules[registered_module_index] = None;
                }

                forward_meta_ams_protocol_data_unit(registrar_state, meta_ams_message.meta_ams_protocol_data_unit, Some(module_number), true, outbox)
            },
            MetaAmsSource::Registrar => forward_meta_ams_protocol_data_unit(registrar_state, meta_ams_message.meta_ams_protocol_data_unit, None, false, outbox),
            MetaAmsSource::Other => Ok(()),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.6.4 Unregistration
    pub fn receive_i_am_stopping<Address, ManagementInformationBaseError>(&self, meta_ams_module_state: &mut MetaAmsModuleState<'_, Address>, module_state: &mut ModuleState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        if meta_ams_message.meta_ams_header.senders_venture_number != meta_ams_module_state.venture_number {
            return Ok(());
        }

        let module_identifier = ModuleIdentifier::from(meta_ams_message.meta_ams_header.reference);

        if module_identifier.unit_number == module_state.unit_number && module_identifier.module_number == module_state.module_number {
            meta_ams_module_state.registration_state = RegistrationState::Stopped;

            return outbox.indicate(MetaAmsIndication::ModuleIsDeadIndication(ModuleIsDeadIndication));
        }

        forget_module(module_state, module_identifier.unit_number, module_identifier.module_number, outbox)
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::MetaAmsIndication;
    use crate::function::meta_ams_module_state::RegistrationState;
    use crate::function::registrar_state::NotedRegistrar;
    use crate::function::test::ModulePools;
    use crate::function::test::TEST_META_AMS_CONFIGURATION;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestMessage;
    use crate::function::test::TestOutbox;
    use crate::function::test::TestRegistrarPools;
    use crate::function::test::VENTURE_NUMBER;
    use crate::function::test::indications;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::function::test::registered_module;
    use crate::function::test::transmission_count;
    use crate::function::test::transmitted;
    use crate::function::unregistration_procedure::unregistration_procedure::UnregistrationProcedure;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
    use crate::service::asynchronous_message_service::module_is_dead_indication::ModuleIsDeadIndication;

    fn module_identifier(module_number: u8) -> u32 {
        u32::from(ModuleIdentifier { module_number, unit_number: 0, role_number: 3 })
    }

    #[test]
    fn unregisters_and_ceases() {
        let procedure = UnregistrationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (module_state, mut meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        assert_eq!(procedure.unregister(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::Stopped);

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 20);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::IAmStopping);
        assert_eq!(meta_ams_message.meta_ams_header.reference, module_identifier(1));

        outbox.clear();
        meta_ams_module_state.registrar_address = None;

        assert_eq!(procedure.unregister(&TestManagementInformationBase, &mut meta_ams_module_state, &module_state, Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 0);
        assert_eq!(indications(&outbox).next(), Some(&MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::RegistrarLocationFailed))));
    }

    #[test]
    fn forwards_i_am_stopping() {
        let procedure = UnregistrationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let mut registrar_state = registrar_pools.registrar_state();
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        registrar_state.registered_modules[0] = registered_module(1);
        registrar_state.registered_modules[1] = registered_module(2);
        registrar_state.noted_registrars[0] = Some(NotedRegistrar { unit_number: 1, address: 40 });

        let from_member = TestMessage::new(MetaAmsProtocolDataUnitType::IAmStopping, VENTURE_NUMBER, 0, 3, module_identifier(1), &[]);

        assert_eq!(procedure.forward::<u32, ()>(&mut registrar_state, &from_member.message(), &mut outbox), Ok(()));
        assert_eq!(registrar_state.registered_module_index(1), None);
        assert_eq!(transmission_count(&outbox), 2);
        assert_eq!(transmitted(&outbox, 0).0, 22);
        assert_eq!(transmitted(&outbox, 1).0, 40);

        outbox.clear();

        let from_registrar = TestMessage::new(MetaAmsProtocolDataUnitType::IAmStopping, VENTURE_NUMBER, 1, 3, 0, &[]);

        assert_eq!(procedure.forward::<u32, ()>(&mut registrar_state, &from_registrar.message(), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 1);
        assert_eq!(transmitted(&outbox, 0).0, 22);

        outbox.clear();

        let from_other = TestMessage::new(MetaAmsProtocolDataUnitType::IAmStopping, VENTURE_NUMBER + 1, 1, 3, 0, &[]);

        assert_eq!(procedure.forward::<u32, ()>(&mut registrar_state, &from_other.message(), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 0);
    }

    #[test]
    fn forgets_stopped_modules() {
        let procedure = UnregistrationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (mut module_state, mut meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        module_state.noted_modules[0] = Some(noted_module(0, 2, 3));
        module_state.noted_subscriptions[0] = Some(noted_assertion(2, 5));
        module_state.noted_invitations[0] = Some(noted_assertion(2, 6));

        let i_am_stopping = TestMessage::new(MetaAmsProtocolDataUnitType::IAmStopping, VENTURE_NUMBER, 0, 0, module_identifier(2), &[]);

        assert_eq!(procedure.receive_i_am_stopping::<u32, ()>(&mut meta_ams_module_state, &mut module_state, &i_am_stopping.message(), &mut outbox), Ok(()));
        assert_eq!(module_state.noted_modules[0], None);
        assert_eq!(module_state.noted_subscriptions[0], None);
        assert_eq!(module_state.noted_invitations[0], None);
        assert_eq!(indications(&outbox).count(), 3);

        outbox.clear();

        let i_am_stopping = TestMessage::new(MetaAmsProtocolDataUnitType::IAmStopping, VENTURE_NUMBER, 0, 0, module_identifier(1), &[]);

        assert_eq!(procedure.receive_i_am_stopping::<u32, ()>(&mut meta_ams_module_state, &mut module_state, &i_am_stopping.message(), &mut outbox), Ok(()));
        assert_eq!(meta_ams_module_state.registration_state, RegistrationState::Stopped);
        assert_eq!(indications(&outbox).next(), Some(&MetaAmsIndication::ModuleIsDeadIndication(ModuleIsDeadIndication)));
    }
}
