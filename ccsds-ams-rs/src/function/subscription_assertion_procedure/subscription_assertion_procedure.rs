pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsMessage;
pub use crate::function::MetaAmsProcedureError;
pub use crate::function::Outbox;
pub use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;

use core::time::Duration;

use crate::function::MetaAmsIndication;
use crate::function::encode_subscription_assertion_structure;
use crate::function::forward_by_source;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
use crate::function::module_header;
use crate::function::module_state::module_state::ModuleState;
use crate::function::note_subscription;
use crate::function::noted_assertion;
use crate::function::own_module_identifier;
use crate::function::registrar_state::registrar_state::RegistrarState;
use crate::function::transmit_meta_ams_protocol_data_unit;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::subscription_assertion_structure::SubscriptionAssertionStructure;
use crate::service::asynchronous_message_service::FLOW_LABEL_DEFAULT;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::PRIORITY_DEFAULT;
use crate::service::asynchronous_message_service::SUBJECT_NUMBER_ALL_SUBJECTS;
use crate::service::asynchronous_message_service::fault_indication::FaultIndication;

/// CCSDS 735.1-B-1 - 4.2.10 Subscription Assertion
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubscriptionAssertionProcedure<'c> {
    pub meta_ams_configuration: MetaAmsConfiguration<'c>,
}

impl<'c> SubscriptionAssertionProcedure<'c> {
    /// CCSDS 735.1-B-1 - 4.2.10 Subscription Assertion
    pub fn new(meta_ams_configuration: MetaAmsConfiguration<'c>) -> Self {
        Self { meta_ams_configuration }
    }

    /// CCSDS 735.1-B-1 - 4.2.10.1 Subscription Assertion
    #[allow(clippy::too_many_arguments)]
    pub fn assert_subscription<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &mut ModuleState<'_, ManagementInformationBase::Address>, assert_subscription_request: &AssertSubscriptionRequest, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let fault_expression = if !management_information_base.is_authorized_receiver(assert_subscription_request.subject_number, Some(module_state.role_number)) {
            Some(FaultExpression::NotAuthorizedReceiver)
        } else if assert_subscription_request.subject_number == SUBJECT_NUMBER_ALL_SUBJECTS && assert_subscription_request.continuum_number_of_publishers != management_information_base.local_continuum_number() {
            Some(FaultExpression::AllSubjectsOutsideLocalContinuum)
        } else if meta_ams_module_state.registrar_address.is_none() {
            Some(FaultExpression::RegistrarLocationFailed)
        } else {
            None
        };

        if let Some(fault_expression) = fault_expression {
            return outbox.indicate(MetaAmsIndication::FaultIndication(FaultIndication::new(fault_expression)));
        }

        let registrar_address = match meta_ams_module_state.registrar_address.clone() {
            Some(registrar_address) => registrar_address,
            None => return Ok(()),
        };

        let priority = match assert_subscription_request.priority {
            Some(priority) => priority,
            None => PRIORITY_DEFAULT,
        };

        let flow_label = match assert_subscription_request.flow_label {
            Some(flow_label) => flow_label,
            None => FLOW_LABEL_DEFAULT,
        };

        let noted_subscription = noted_assertion(own_module_identifier(module_state), assert_subscription_request.subject_number, assert_subscription_request.continuum_number_of_publishers, assert_subscription_request.unit_number_of_publishers, assert_subscription_request.role_number_of_publishers, management_information_base.delivery_vector_number(assert_subscription_request.service_mode), priority, flow_label);
        let meta_ams_header = module_header(MetaAmsProtocolDataUnitType::Subscribe, meta_ams_module_state, module_state, u32::from(own_module_identifier(module_state)));

        if let Err(meta_ams_procedure_error) = transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| encode_subscription_assertion_structure(&noted_subscription, buffer), registrar_address, outbox) {
            return Err(meta_ams_procedure_error);
        }

        note_subscription(management_information_base, module_state, noted_subscription, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.10.2 Subscription Assertion
    pub fn forward<Address: Clone, ManagementInformationBaseError>(&self, registrar_state: &RegistrarState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        forward_by_source(registrar_state, meta_ams_message, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.10.4 Subscription Assertion
    pub fn receive<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &mut ModuleState<'_, ManagementInformationBase::Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let module_identifier = ModuleIdentifier::from(meta_ams_message.meta_ams_header.reference);

        if meta_ams_message.meta_ams_header.senders_venture_number != meta_ams_module_state.venture_number || module_identifier == own_module_identifier(module_state) {
            return Ok(());
        }

        let subscription_assertion_structure = match SubscriptionAssertionStructure::new(meta_ams_message.supplementary_data) {
            Ok(subscription_assertion_structure) => subscription_assertion_structure,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        let noted_subscription = noted_assertion(module_identifier, subscription_assertion_structure.subject_number(), subscription_assertion_structure.continuum_number(), subscription_assertion_structure.unit_number(), subscription_assertion_structure.role_number(), subscription_assertion_structure.delivery_vector_number(), subscription_assertion_structure.priority(), subscription_assertion_structure.flow_label());

        note_subscription(management_information_base, module_state, noted_subscription, outbox)
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::MetaAmsIndication;
    use crate::function::encode_subscription_assertion_structure;
    use crate::function::registrar_state::NotedRegistrar;
    use crate::function::subscription_assertion_procedure::subscription_assertion_procedure::SubscriptionAssertionProcedure;
    use crate::function::test::BEST_EFFORT;
    use crate::function::test::ModulePools;
    use crate::function::test::RESTRICTED_SUBJECT_NUMBER;
    use crate::function::test::TEST_META_AMS_CONFIGURATION;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestMessage;
    use crate::function::test::TestOutbox;
    use crate::function::test::TestRegistrarPools;
    use crate::function::test::VENTURE_NUMBER;
    use crate::function::test::indications;
    use crate::function::test::noted_assertion;
    use crate::function::test::registered_module;
    use crate::function::test::transmission_count;
    use crate::function::test::transmitted;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::subscription_assertion_structure::SubscriptionAssertionStructure;
    use crate::service::asynchronous_message_service::SUBJECT_NUMBER_ALL_SUBJECTS;
    use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
    use crate::service::asynchronous_message_service::fault_indication::FaultExpression;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;

    fn subscribe(module_number: u8, venture_number: u8, buffer: &mut [u8]) -> TestMessage {
        let subscription_assertion_structure_length = encode_subscription_assertion_structure(&noted_assertion(module_number, 5), buffer).unwrap();
        let module_identifier = ModuleIdentifier { module_number, unit_number: 0, role_number: 3 };

        TestMessage::new(MetaAmsProtocolDataUnitType::Subscribe, venture_number, 0, 3, u32::from(module_identifier), &buffer[..subscription_assertion_structure_length])
    }

    #[test]
    fn asserts_subscription() {
        let procedure = SubscriptionAssertionProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (mut module_state, meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let assert_subscription_request = AssertSubscriptionRequest::new(5, BEST_EFFORT, None, None, 0, 0, 0).unwrap();

        assert_eq!(procedure.assert_subscription(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &assert_subscription_request, Duration::ZERO, &mut outbox), Ok(()));

        let (address, meta_ams_message) = transmitted(&outbox, 0);
        let subscription_assertion_structure = SubscriptionAssertionStructure::new(meta_ams_message.supplementary_data).unwrap();

        assert_eq!(address, 20);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::Subscribe);
        assert_eq!(meta_ams_message.meta_ams_header.reference, u32::from(ModuleIdentifier { module_number: 1, unit_number: 0, role_number: 3 }));
        assert_eq!(subscription_assertion_structure.subject_number(), 5);
        assert_eq!(subscription_assertion_structure.delivery_vector_number(), 1);
        assert_eq!(subscription_assertion_structure.priority(), 8);
        assert_eq!(subscription_assertion_structure.flow_label(), 0);
        assert!(module_state.is_noted_subscription(&noted_assertion(1, 5)));
        assert!(matches!(indications(&outbox).next(), Some(MetaAmsIndication::AssertSubscriptionIndication(_))));
    }

    #[test]
    fn rejects_subscription() {
        let procedure = SubscriptionAssertionProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (mut module_state, mut meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let unauthorized = AssertSubscriptionRequest::new(RESTRICTED_SUBJECT_NUMBER, BEST_EFFORT, None, None, 0, 0, 0).unwrap();
        let all_subjects = AssertSubscriptionRequest::new(SUBJECT_NUMBER_ALL_SUBJECTS, BEST_EFFORT, None, None, 2, 0, 0).unwrap();
        let assert_subscription_request = AssertSubscriptionRequest::new(5, BEST_EFFORT, None, None, 0, 0, 0).unwrap();

        assert_eq!(procedure.assert_subscription(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &unauthorized, Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(procedure.assert_subscription(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &all_subjects, Duration::ZERO, &mut outbox), Ok(()));

        meta_ams_module_state.registrar_address = None;

        assert_eq!(procedure.assert_subscription(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &assert_subscription_request, Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 0);

        let mut faults = indications(&outbox);

        assert_eq!(faults.next(), Some(&MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::NotAuthorizedReceiver))));
        assert_eq!(faults.next(), Some(&MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::AllSubjectsOutsideLocalContinuum))));
        assert_eq!(faults.next(), Some(&MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::RegistrarLocationFailed))));
        assert_eq!(faults.next(), None);
        assert!(!module_state.is_noted_subscription(&noted_assertion(1, 5)));
    }

    #[test]
    fn forwards_subscription() {
        let procedure = SubscriptionAssertionProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let registrar_state = registrar_pools.registrar_state();
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let mut buffer = [0u8; 16];

        registrar_state.registered_modules[0] = registered_module(1);
        registrar_state.registered_modules[1] = registered_module(2);
        registrar_state.noted_registrars[0] = Some(NotedRegistrar { unit_number: 1, address: 40 });

        assert_eq!(procedure.forward::<u32, ()>(&registrar_state, &subscribe(1, VENTURE_NUMBER, &mut buffer).message(), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 2);
        assert_eq!(transmitted(&outbox, 0).0, 22);
        assert_eq!(transmitted(&outbox, 1).0, 40);

        outbox.clear();

        assert_eq!(procedure.forward::<u32, ()>(&registrar_state, &subscribe(3, VENTURE_NUMBER, &mut buffer).message(), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 0);
    }

    #[test]
    fn receives_subscription() {
        let procedure = SubscriptionAssertionProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (mut module_state, meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let mut buffer = [0u8; 16];

        assert_eq!(procedure.receive(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &subscribe(1, VENTURE_NUMBER, &mut buffer).message(), &mut outbox), Ok(()));
        assert_eq!(procedure.receive(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &subscribe(2, VENTURE_NUMBER + 1, &mut buffer).message(), &mut outbox), Ok(()));
        assert_eq!(indications(&outbox).count(), 0);
        assert_eq!(procedure.receive(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &subscribe(2, VENTURE_NUMBER, &mut buffer).message(), &mut outbox), Ok(()));
        assert!(module_state.is_noted_subscription(&noted_assertion(2, 5)));
        assert!(matches!(indications(&outbox).next(), Some(MetaAmsIndication::AssertSubscriptionIndication(_))));
    }
}
