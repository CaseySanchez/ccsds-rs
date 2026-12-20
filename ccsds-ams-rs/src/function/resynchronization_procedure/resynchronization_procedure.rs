pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsMessage;
pub use crate::function::MetaAmsProcedureError;
pub use crate::function::Outbox;

use core::time::Duration;

use crate::function::MetaAmsSource;
use crate::function::encode_module_status_list;
use crate::function::forget_invitation;
use crate::function::forget_module;
use crate::function::forget_subscription;
use crate::function::forward_meta_ams_protocol_data_unit;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::management_information_base::RegistrarManagementInformationBase;
use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
use crate::function::meta_ams_source;
use crate::function::module_header;
use crate::function::module_state::NotedAssertion;
use crate::function::module_state::module_state::ModuleState;
use crate::function::note_invitation;
use crate::function::note_subscription;
use crate::function::noted_assertion;
use crate::function::noted_module_from_contact_summary;
use crate::function::own_module_identifier;
use crate::function::registrar_header;
use crate::function::registrar_state::RegistrarStatus;
use crate::function::registrar_state::registrar_state::RegistrarState;
use crate::function::store_meta_ams_protocol_data_unit;
use crate::function::transmit_meta_ams_protocol_data_unit;
use crate::function::transmit_to_cell;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_list::ModuleList;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_status_list::ModuleStatusList;

/// CCSDS 735.1-B-1 - 4.2.9 Resynchronization
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResynchronizationProcedure<'c> {
    pub meta_ams_configuration: MetaAmsConfiguration<'c>,
}

impl<'c> ResynchronizationProcedure<'c> {
    /// CCSDS 735.1-B-1 - 4.2.9 Resynchronization
    pub fn new(meta_ams_configuration: MetaAmsConfiguration<'c>) -> Self {
        Self { meta_ams_configuration }
    }

    /// CCSDS 735.1-B-1 - 4.2.9.1 Resynchronization
    pub fn next_expiration<ManagementInformationBase: RegistrarManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, registrar_state: &RegistrarState<'_, ManagementInformationBase::Address>) -> Option<Duration> {
        let resynchronization_interval = management_information_base.resynchronization_interval();

        if registrar_state.status != RegistrarStatus::Running || resynchronization_interval.is_zero() {
            return None;
        }

        registrar_state.resynchronization_sent.checked_add(resynchronization_interval)
    }

    /// CCSDS 735.1-B-1 - 4.2.9.1 Resynchronization
    pub fn resynchronize<ManagementInformationBase: RegistrarManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, registrar_state: &mut RegistrarState<'_, ManagementInformationBase::Address>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let resynchronization_interval = management_information_base.resynchronization_interval();

        if registrar_state.status != RegistrarStatus::Running || resynchronization_interval.is_zero() || now.saturating_sub(registrar_state.resynchronization_sent) < resynchronization_interval {
            return Ok(());
        }

        registrar_state.resynchronization_sent = now;

        let mut module_numbers = [0u8; 255];
        let mut number_of_modules = 0;

        for registered_module in registrar_state.registered_modules.iter().flatten() {
            match module_numbers.get_mut(number_of_modules) {
                Some(module_number) => *module_number = registered_module.module_number,
                None => return Err(MetaAmsProcedureError::PoolFull),
            }

            number_of_modules += 1;
        }

        let module_identifier = ModuleIdentifier {
            module_number: 0,
            unit_number: registrar_state.unit_number,
            role_number: 0,
        };

        let meta_ams_header = registrar_header(MetaAmsProtocolDataUnitType::CellStatus, registrar_state, u32::from(module_identifier));
        let module_numbers = &module_numbers[..number_of_modules];

        let (message_start, message_end) = match store_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| ModuleList::encode(module_numbers, buffer), outbox) {
            Ok(range) => range,
            Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
        };

        transmit_to_cell(registrar_state, message_start, message_end, None, true, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.9.2 Resynchronization
    pub fn forward<ManagementInformationBase: RegistrarManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, registrar_state: &RegistrarState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let resynchronization = !management_information_base.resynchronization_interval().is_zero();

        match meta_ams_source(registrar_state, &meta_ams_message.meta_ams_header) {
            MetaAmsSource::Member(module_number) if meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type == MetaAmsProtocolDataUnitType::ModuleStatus => forward_meta_ams_protocol_data_unit(registrar_state, meta_ams_message.meta_ams_protocol_data_unit, Some(module_number), true, outbox),
            MetaAmsSource::Registrar if resynchronization => forward_meta_ams_protocol_data_unit(registrar_state, meta_ams_message.meta_ams_protocol_data_unit, None, false, outbox),
            _ => Ok(()),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.9.3 Resynchronization
    #[allow(clippy::too_many_arguments)]
    pub fn receive_cell_status<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &mut ModuleState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        if meta_ams_message.meta_ams_header.senders_venture_number != meta_ams_module_state.venture_number {
            return Ok(());
        }

        let unit_number = ModuleIdentifier::from(meta_ams_message.meta_ams_header.reference).unit_number;

        let module_list = match ModuleList::new(meta_ams_message.supplementary_data) {
            Ok(module_list) => module_list,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        for noted_module_index in 0..module_state.noted_modules.len() {
            let module_number = match &module_state.noted_modules[noted_module_index] {
                Some(noted_module) if noted_module.unit_number == unit_number && !module_list.module_numbers().contains(&noted_module.module_number) => noted_module.module_number,
                _ => continue,
            };

            if let Err(meta_ams_procedure_error) = forget_module(module_state, unit_number, module_number, outbox) {
                return Err(meta_ams_procedure_error);
            }
        }

        if unit_number != module_state.unit_number {
            return Ok(());
        }

        let registrar_address = match meta_ams_module_state.registrar_address.clone() {
            Some(registrar_address) => registrar_address,
            None => return Ok(()),
        };

        let meta_ams_header = module_header(MetaAmsProtocolDataUnitType::ModuleStatus, meta_ams_module_state, module_state, u32::from(own_module_identifier(module_state)));
        let contact_summary = meta_ams_module_state.contact_summary();
        let own_module_state: &ModuleState<'_, ManagementInformationBase::Address> = module_state;

        transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| encode_module_status_list(own_module_state, contact_summary, buffer), registrar_address, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.9.6 Resynchronization
    pub fn receive_module_status<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &mut ModuleState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        if meta_ams_message.meta_ams_header.senders_venture_number != meta_ams_module_state.venture_number {
            return Ok(());
        }

        let module_status_list = match ModuleStatusList::new(meta_ams_message.supplementary_data) {
            Ok(module_status_list) => module_status_list,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        if let Err(supplementary_data_error) = module_status_list.validate() {
            return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error));
        }

        for module_status_structure in module_status_list.module_status_structures() {
            let module_identifier = ModuleIdentifier {
                module_number: module_status_structure.module_number(),
                unit_number: module_status_structure.unit_number(),
                role_number: module_status_structure.role_number(),
            };

            if module_identifier == own_module_identifier(module_state) {
                continue;
            }

            let noted_module = match noted_module_from_contact_summary(management_information_base, module_identifier.unit_number, module_identifier.module_number, module_identifier.role_number, &module_status_structure.contact_summary()) {
                Ok(noted_module) => noted_module,
                Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
            };

            let conflicting = match module_state.noted_module_index(module_identifier.unit_number, module_identifier.module_number) {
                Some(noted_module_index) => match &module_state.noted_modules[noted_module_index] {
                    Some(currently_noted_module) => currently_noted_module.meta_ams_address != noted_module.meta_ams_address || currently_noted_module.role_number != noted_module.role_number,
                    None => false,
                },
                None => false,
            };

            if conflicting && let Err(meta_ams_procedure_error) = forget_module(module_state, module_identifier.unit_number, module_identifier.module_number, outbox) {
                return Err(meta_ams_procedure_error);
            }

            if module_state.noted_module_index(module_identifier.unit_number, module_identifier.module_number).is_none()
                && let Err(module_state_error) = module_state.note_module(noted_module)
            {
                return Err(MetaAmsProcedureError::ModuleStateError(module_state_error));
            }

            let declaration_structure = module_status_structure.declaration_structure();
            let subscription_list = declaration_structure.subscription_list();
            let invitation_list = declaration_structure.invitation_list();

            let declared_subscription = |noted_subscription: &NotedAssertion| {
                subscription_list.subscription_assertion_structures().any(|subscription_assertion_structure| subscription_assertion_structure.subject_number() == noted_subscription.subject_number && subscription_assertion_structure.continuum_number() == noted_subscription.continuum_number && subscription_assertion_structure.unit_number() == noted_subscription.unit_number && subscription_assertion_structure.role_number() == noted_subscription.role_number)
            };

            let declared_invitation = |noted_invitation: &NotedAssertion| {
                invitation_list.invitation_assertion_structures().any(|invitation_assertion_structure| invitation_assertion_structure.subject_number() == noted_invitation.subject_number && invitation_assertion_structure.continuum_number() == noted_invitation.continuum_number && invitation_assertion_structure.unit_number() == noted_invitation.unit_number && invitation_assertion_structure.role_number() == noted_invitation.role_number)
            };

            for index in 0..module_state.noted_subscriptions.len() {
                if let Some(noted_subscription) = module_state.noted_subscriptions[index]
                    && noted_subscription.asserting_unit_number == module_identifier.unit_number
                    && noted_subscription.asserting_module_number == module_identifier.module_number
                    && !declared_subscription(&noted_subscription)
                    && let Err(meta_ams_procedure_error) = forget_subscription(module_state, &noted_subscription, outbox)
                {
                    return Err(meta_ams_procedure_error);
                }
            }

            for index in 0..module_state.noted_invitations.len() {
                if let Some(noted_invitation) = module_state.noted_invitations[index]
                    && noted_invitation.asserting_unit_number == module_identifier.unit_number
                    && noted_invitation.asserting_module_number == module_identifier.module_number
                    && !declared_invitation(&noted_invitation)
                    && let Err(meta_ams_procedure_error) = forget_invitation(module_state, &noted_invitation, outbox)
                {
                    return Err(meta_ams_procedure_error);
                }
            }

            for subscription_assertion_structure in subscription_list.subscription_assertion_structures() {
                let noted_subscription = noted_assertion(module_identifier, subscription_assertion_structure.subject_number(), subscription_assertion_structure.continuum_number(), subscription_assertion_structure.unit_number(), subscription_assertion_structure.role_number(), subscription_assertion_structure.delivery_vector_number(), subscription_assertion_structure.priority(), subscription_assertion_structure.flow_label());

                if !module_state.is_noted_subscription(&noted_subscription)
                    && let Err(meta_ams_procedure_error) = note_subscription(management_information_base, module_state, noted_subscription, outbox)
                {
                    return Err(meta_ams_procedure_error);
                }
            }

            for invitation_assertion_structure in invitation_list.invitation_assertion_structures() {
                let noted_invitation = noted_assertion(module_identifier, invitation_assertion_structure.subject_number(), invitation_assertion_structure.continuum_number(), invitation_assertion_structure.unit_number(), invitation_assertion_structure.role_number(), invitation_assertion_structure.delivery_vector_number(), invitation_assertion_structure.priority(), invitation_assertion_structure.flow_label());

                if !module_state.is_noted_invitation(&noted_invitation)
                    && let Err(meta_ams_procedure_error) = note_invitation(management_information_base, module_state, noted_invitation, outbox)
                {
                    return Err(meta_ams_procedure_error);
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::encode_module_status_list;
    use crate::function::module_state::NotedAssertion;
    use crate::function::registrar_state::NotedRegistrar;
    use crate::function::registrar_state::RegistrarStatus;
    use crate::function::resynchronization_procedure::resynchronization_procedure::ResynchronizationProcedure;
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
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_list::ModuleList;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::module_status_list::ModuleStatusList;

    fn cell_status(unit_number: u16, module_numbers: &[u8]) -> TestMessage {
        let mut module_list = [0u8; 8];
        let module_list_length = ModuleList::encode(module_numbers, &mut module_list).unwrap();

        TestMessage::new(MetaAmsProtocolDataUnitType::CellStatus, VENTURE_NUMBER, unit_number, 0, u32::from(ModuleIdentifier { module_number: 0, unit_number, role_number: 0 }), &module_list[..module_list_length])
    }

    #[test]
    fn resynchronizes_cell() {
        let procedure = ResynchronizationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let mut registrar_state = registrar_pools.registrar_state();
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        registrar_state.registered_modules[0] = registered_module(1);
        registrar_state.registered_modules[2] = registered_module(3);
        registrar_state.noted_registrars[0] = Some(NotedRegistrar { unit_number: 1, address: 40 });

        assert_eq!(procedure.resynchronize(&TestManagementInformationBase, &mut registrar_state, Duration::from_secs(59), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 0);
        assert_eq!(procedure.resynchronize(&TestManagementInformationBase, &mut registrar_state, Duration::from_secs(60), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 3);

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 21);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::CellStatus);
        assert_eq!(meta_ams_message.meta_ams_header.reference, 0);
        assert_eq!(ModuleList::new(meta_ams_message.supplementary_data).unwrap().module_numbers(), &[1, 3]);
        assert_eq!(transmitted(&outbox, 2).0, 40);
    }

    #[test]
    fn forwards_cell_status_and_module_status() {
        let procedure = ResynchronizationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let registrar_state = registrar_pools.registrar_state();
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        registrar_state.registered_modules[0] = registered_module(1);
        registrar_state.registered_modules[1] = registered_module(2);
        registrar_state.noted_registrars[0] = Some(NotedRegistrar { unit_number: 1, address: 40 });

        assert_eq!(procedure.forward(&TestManagementInformationBase, &registrar_state, &cell_status(1, &[]).message(), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 2);

        outbox.clear();

        let module_status = TestMessage::new(MetaAmsProtocolDataUnitType::ModuleStatus, VENTURE_NUMBER, 0, 3, u32::from(ModuleIdentifier { module_number: 1, unit_number: 0, role_number: 3 }), &[]);

        assert_eq!(procedure.forward(&TestManagementInformationBase, &registrar_state, &module_status.message(), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 2);
        assert_eq!(transmitted(&outbox, 0).0, 22);
        assert_eq!(transmitted(&outbox, 1).0, 40);
    }

    #[test]
    fn reconciles_cell_status() {
        let procedure = ResynchronizationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (mut module_state, meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        module_state.noted_modules[0] = Some(noted_module(0, 2, 3));
        module_state.noted_modules[1] = Some(noted_module(0, 3, 3));
        module_state.noted_modules[2] = Some(noted_module(1, 2, 3));

        assert_eq!(procedure.receive_cell_status(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &cell_status(0, &[1, 3]).message(), Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(module_state.noted_module_index(0, 2), None);
        assert_eq!(module_state.noted_module_index(0, 3), Some(1));
        assert_eq!(module_state.noted_module_index(1, 2), Some(2));

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 20);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::ModuleStatus);
        assert_eq!(ModuleStatusList::new(meta_ams_message.supplementary_data).unwrap().validate(), Ok(()));

        outbox.clear();

        assert_eq!(procedure.receive_cell_status(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &cell_status(1, &[]).message(), Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(module_state.noted_module_index(1, 2), None);
        assert_eq!(transmission_count(&outbox), 0);
    }

    #[test]
    fn reconciles_module_status() {
        let procedure = ResynchronizationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut first_pools = ModulePools::new();
        let mut second_pools = ModulePools::new();
        let (first_module_state, first_meta_ams_module_state) = first_pools.states(2, Some(20));
        let (mut second_module_state, second_meta_ams_module_state) = second_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let mut module_status_list = [0u8; 128];

        first_module_state.noted_subscriptions[0] = Some(noted_assertion(2, 5));
        first_module_state.noted_invitations[0] = Some(noted_assertion(2, 6));

        let module_status_list_length = encode_module_status_list(&first_module_state, first_meta_ams_module_state.contact_summary(), &mut module_status_list).unwrap();
        let module_status = TestMessage::new(MetaAmsProtocolDataUnitType::ModuleStatus, VENTURE_NUMBER, 0, 3, 0, &module_status_list[..module_status_list_length]);

        second_module_state.noted_modules[0] = Some(noted_module(0, 2, 3));
        second_module_state.noted_subscriptions[0] = Some(noted_assertion(2, 7));
        second_module_state.noted_invitations[0] = Some(noted_assertion(2, 6));

        assert_eq!(procedure.receive_module_status(&TestManagementInformationBase, &second_meta_ams_module_state, &mut second_module_state, &module_status.message(), &mut outbox), Ok(()));
        assert_eq!(second_module_state.noted_modules[0].as_ref().unwrap().meta_ams_address, Some(21));
        assert_eq!(second_module_state.noted_subscriptions[0], Some(noted_assertion(2, 5)));
        assert_eq!(second_module_state.noted_invitations[0], Some(noted_assertion(2, 6)));

        let mut indication_count = indications(&outbox).count();

        assert_eq!(indication_count, 5);

        outbox.clear();

        assert_eq!(procedure.receive_module_status(&TestManagementInformationBase, &second_meta_ams_module_state, &mut second_module_state, &module_status.message(), &mut outbox), Ok(()));

        indication_count = indications(&outbox).count();

        assert_eq!(indication_count, 0);
        assert_eq!(second_module_state.noted_subscriptions.iter().flatten().count(), 1);
        assert_eq!(second_module_state.noted_invitations[1], None::<NotedAssertion>);
    }

    #[test]
    fn reports_resynchronization_deadline() {
        let procedure = ResynchronizationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let mut registrar_state = registrar_pools.registrar_state();

        registrar_state.resynchronization_sent = Duration::from_secs(15);

        assert_eq!(procedure.next_expiration(&TestManagementInformationBase, &registrar_state), Some(Duration::from_secs(75)));

        registrar_state.status = RegistrarStatus::Stopped;

        assert_eq!(procedure.next_expiration(&TestManagementInformationBase, &registrar_state), None);
    }
}
