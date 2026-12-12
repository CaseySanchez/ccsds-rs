pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsMessage;
pub use crate::function::MetaAmsProcedureError;
pub use crate::function::Outbox;
pub use crate::service::asynchronous_message_service::cancel_invitation_request::CancelInvitationRequest;

use core::time::Duration;

use crate::function::MetaAmsIndication;
use crate::function::forget_invitation;
use crate::function::forward_by_source;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::meta_ams_module_state::meta_ams_module_state::MetaAmsModuleState;
use crate::function::module_header;
use crate::function::module_state::NotedAssertion;
use crate::function::module_state::module_state::ModuleState;
use crate::function::noted_assertion;
use crate::function::own_module_identifier;
use crate::function::registrar_state::registrar_state::RegistrarState;
use crate::function::transmit_meta_ams_protocol_data_unit;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::ModuleIdentifier;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::INVITATION_CANCELLATION_STRUCTURE_LENGTH;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::SupplementaryDataError;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::invitation_cancellation_structure::InvitationCancellationStructure;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::invitation_cancellation_structure_mut::InvitationCancellationStructureMut;
use crate::service::asynchronous_message_service::FaultExpression;
use crate::service::asynchronous_message_service::fault_indication::FaultIndication;

/// CCSDS 735.1-B-1 - 4.2.13 Invitation Cancellation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvitationCancellationProcedure<'c> {
    pub meta_ams_configuration: MetaAmsConfiguration<'c>,
}

impl<'c> InvitationCancellationProcedure<'c> {
    /// CCSDS 735.1-B-1 - 4.2.13 Invitation Cancellation
    pub fn new(meta_ams_configuration: MetaAmsConfiguration<'c>) -> Self {
        Self { meta_ams_configuration }
    }

    /// CCSDS 735.1-B-1 - 4.2.13.1 Invitation Cancellation
    #[allow(clippy::too_many_arguments)]
    pub fn cancel<ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, meta_ams_module_state: &MetaAmsModuleState<'_, ManagementInformationBase::Address>, module_state: &mut ModuleState<'_, ManagementInformationBase::Address>, cancel_invitation_request: &CancelInvitationRequest, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        let noted_invitation = noted_assertion(own_module_identifier(module_state), cancel_invitation_request.subject_number, cancel_invitation_request.continuum_number_of_invitees, cancel_invitation_request.unit_number_of_invitees, cancel_invitation_request.role_number_of_invitees, 0, 0, 0);

        let fault_expression = if !module_state.is_noted_invitation(&noted_invitation) {
            Some(FaultExpression::RedundantCancellation)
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

        let meta_ams_header = module_header(MetaAmsProtocolDataUnitType::Disinvite, meta_ams_module_state, module_state, u32::from(own_module_identifier(module_state)));

        if let Err(meta_ams_procedure_error) = transmit_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, |buffer| encode_invitation_cancellation_structure(&noted_invitation, buffer), registrar_address, outbox) {
            return Err(meta_ams_procedure_error);
        }

        forget_invitation(module_state, &noted_invitation, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.13.2 Invitation Cancellation
    pub fn forward<Address: Clone, ManagementInformationBaseError>(&self, registrar_state: &RegistrarState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        forward_by_source(registrar_state, meta_ams_message, outbox)
    }

    /// CCSDS 735.1-B-1 - 4.2.13.4 Invitation Cancellation
    pub fn receive<Address, ManagementInformationBaseError>(&self, meta_ams_module_state: &MetaAmsModuleState<'_, Address>, module_state: &mut ModuleState<'_, Address>, meta_ams_message: &MetaAmsMessage<'_>, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        let module_identifier = ModuleIdentifier::from(meta_ams_message.meta_ams_header.reference);

        if meta_ams_message.meta_ams_header.senders_venture_number != meta_ams_module_state.venture_number || module_identifier == own_module_identifier(module_state) {
            return Ok(());
        }

        let invitation_cancellation_structure = match InvitationCancellationStructure::new(meta_ams_message.supplementary_data) {
            Ok(invitation_cancellation_structure) => invitation_cancellation_structure,
            Err(supplementary_data_error) => return Err(MetaAmsProcedureError::SupplementaryDataError(supplementary_data_error)),
        };

        let noted_invitation = noted_assertion(module_identifier, invitation_cancellation_structure.subject_number(), invitation_cancellation_structure.continuum_number(), invitation_cancellation_structure.unit_number(), invitation_cancellation_structure.role_number(), 0, 0, 0);

        forget_invitation(module_state, &noted_invitation, outbox)
    }
}

/// CCSDS 735.1-B-1 - 5.1.5.18 Invitation Cancellation Structure
fn encode_invitation_cancellation_structure(noted_invitation: &NotedAssertion, buffer: &mut [u8]) -> Result<usize, SupplementaryDataError> {
    let field = match buffer.get_mut(..INVITATION_CANCELLATION_STRUCTURE_LENGTH) {
        Some(field) => field,
        None => return Err(SupplementaryDataError::InvalidLength),
    };

    let mut invitation_cancellation_structure = match InvitationCancellationStructureMut::new(field) {
        Ok(invitation_cancellation_structure) => invitation_cancellation_structure,
        Err(supplementary_data_error) => return Err(supplementary_data_error),
    };

    invitation_cancellation_structure.set_subject_number(noted_invitation.subject_number);

    if let Err(supplementary_data_error) = invitation_cancellation_structure.set_reserved(0) {
        return Err(supplementary_data_error);
    }

    if let Err(supplementary_data_error) = invitation_cancellation_structure.set_continuum_number(noted_invitation.continuum_number) {
        return Err(supplementary_data_error);
    }

    invitation_cancellation_structure.set_unit_number(noted_invitation.unit_number);
    invitation_cancellation_structure.set_role_number(noted_invitation.role_number);

    Ok(INVITATION_CANCELLATION_STRUCTURE_LENGTH)
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::MetaAmsIndication;
    use crate::function::registrar_state::NotedRegistrar;
    use crate::function::invitation_cancellation_procedure::invitation_cancellation_procedure::InvitationCancellationProcedure;
    use crate::function::invitation_cancellation_procedure::invitation_cancellation_procedure::encode_invitation_cancellation_structure;
    use crate::function::test::ModulePools;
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
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::invitation_cancellation_structure::InvitationCancellationStructure;
    use crate::service::asynchronous_message_service::cancel_invitation_request::CancelInvitationRequest;
    use crate::service::asynchronous_message_service::fault_indication::FaultExpression;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;

    fn disinvite(module_number: u8, venture_number: u8, buffer: &mut [u8]) -> TestMessage {
        let invitation_cancellation_structure_length = encode_invitation_cancellation_structure(&noted_assertion(module_number, 5), buffer).unwrap();
        let module_identifier = ModuleIdentifier { module_number, unit_number: 0, role_number: 3 };

        TestMessage::new(MetaAmsProtocolDataUnitType::Disinvite, venture_number, 0, 3, u32::from(module_identifier), &buffer[..invitation_cancellation_structure_length])
    }

    #[test]
    fn cancels_invitation() {
        let procedure = InvitationCancellationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (mut module_state, mut meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let cancel_invitation_request = CancelInvitationRequest::new(5, 0, 0, 0).unwrap();

        assert_eq!(procedure.cancel(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &cancel_invitation_request, Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 0);
        assert_eq!(indications(&outbox).next(), Some(&MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::RedundantCancellation))));

        outbox.clear();
        module_state.noted_invitations[0] = Some(noted_assertion(1, 5));
        meta_ams_module_state.registrar_address = None;

        assert_eq!(procedure.cancel(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &cancel_invitation_request, Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 0);
        assert_eq!(indications(&outbox).next(), Some(&MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::RegistrarLocationFailed))));
        assert!(module_state.is_noted_invitation(&noted_assertion(1, 5)));

        outbox.clear();
        meta_ams_module_state.registrar_address = Some(20);

        assert_eq!(procedure.cancel(&TestManagementInformationBase, &meta_ams_module_state, &mut module_state, &cancel_invitation_request, Duration::ZERO, &mut outbox), Ok(()));

        let (address, meta_ams_message) = transmitted(&outbox, 0);
        let invitation_cancellation_structure = InvitationCancellationStructure::new(meta_ams_message.supplementary_data).unwrap();

        assert_eq!(address, 20);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::Disinvite);
        assert_eq!(invitation_cancellation_structure.subject_number(), 5);
        assert!(!module_state.is_noted_invitation(&noted_assertion(1, 5)));
        assert!(matches!(indications(&outbox).next(), Some(MetaAmsIndication::CancelInvitationIndication(_))));
    }

    #[test]
    fn forwards_invitation_cancellation() {
        let procedure = InvitationCancellationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut registrar_pools = TestRegistrarPools::new();
        let registrar_state = registrar_pools.registrar_state();
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let mut buffer = [0u8; 16];

        registrar_state.registered_modules[0] = registered_module(1);
        registrar_state.registered_modules[1] = registered_module(2);
        registrar_state.noted_registrars[0] = Some(NotedRegistrar { unit_number: 1, address: 40 });

        assert_eq!(procedure.forward::<u32, ()>(&registrar_state, &disinvite(1, VENTURE_NUMBER, &mut buffer).message(), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 2);
        assert_eq!(transmitted(&outbox, 0).0, 22);
        assert_eq!(transmitted(&outbox, 1).0, 40);
    }

    #[test]
    fn receives_invitation_cancellation() {
        let procedure = InvitationCancellationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut module_pools = ModulePools::new();
        let (mut module_state, meta_ams_module_state) = module_pools.states(1, Some(20));
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();
        let mut buffer = [0u8; 16];

        module_state.noted_invitations[0] = Some(noted_assertion(1, 5));
        module_state.noted_invitations[1] = Some(noted_assertion(2, 5));

        assert_eq!(procedure.receive::<u32, ()>(&meta_ams_module_state, &mut module_state, &disinvite(1, VENTURE_NUMBER, &mut buffer).message(), &mut outbox), Ok(()));
        assert_eq!(procedure.receive::<u32, ()>(&meta_ams_module_state, &mut module_state, &disinvite(2, VENTURE_NUMBER + 1, &mut buffer).message(), &mut outbox), Ok(()));
        assert!(module_state.is_noted_invitation(&noted_assertion(1, 5)));
        assert!(module_state.is_noted_invitation(&noted_assertion(2, 5)));
        assert_eq!(procedure.receive::<u32, ()>(&meta_ams_module_state, &mut module_state, &disinvite(2, VENTURE_NUMBER, &mut buffer).message(), &mut outbox), Ok(()));
        assert!(!module_state.is_noted_invitation(&noted_assertion(2, 5)));
        assert!(matches!(indications(&outbox).next(), Some(MetaAmsIndication::CancelInvitationIndication(_))));
    }
}
