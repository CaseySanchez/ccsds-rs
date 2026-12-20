pub use crate::function::PrivateMessageTransmission;
pub use crate::service::asynchronous_message_service::FaultExpression;
pub use crate::service::asynchronous_message_service::send_request::SendRequest;

use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::module_state::module_state::ModuleState;
use crate::function::private_message_transmission;

/// CCSDS 735.1-B-1 - 4.3.4 Send
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SendProcedure;

impl SendProcedure {
    /// CCSDS 735.1-B-1 - 4.3.4 Send
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.3.4 Send
    pub fn send<ManagementInformationBase: ModuleManagementInformationBase, Address, ApplicationData: AsRef<[u8]>>(&self, management_information_base: &ManagementInformationBase, module_state: &ModuleState<'_, Address>, send_request: &SendRequest<ApplicationData>) -> Result<PrivateMessageTransmission, FaultExpression> {
        private_message_transmission(management_information_base, module_state, send_request.continuum_number_of_destination, send_request.unit_number_of_destination, send_request.module_number_of_destination, send_request.subject_number, send_request.priority, send_request.flow_label)
    }
}

#[cfg(test)]
mod test {
    use crate::function::Destination;
    use crate::function::PrivateMessageTransmission;
    use crate::function::module_state::module_state::ModuleState;
    use crate::function::send_procedure::send_procedure::SendProcedure;
    use crate::function::test::AUTHORIZED_ROLE_NUMBER;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::RESTRICTED_SUBJECT_NUMBER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::send_request::SendRequest;

    #[test]
    fn sends_to_inviting_module() {
        let mut noted_modules = [Some(noted_module(0, 2, 3)), Some(noted_module(0, 3, 3))];
        let mut noted_invitations = [Some(noted_assertion(3, 6)), Some(noted_assertion(2, 0))];
        let module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut [], &mut noted_invitations, &mut []);
        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, Some(1), None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(SendProcedure::new().send(&TestManagementInformationBase, &module_state, &send_request), Ok(PrivateMessageTransmission::Local(Destination { noted_module_index: 0, delivery_vector_number: 1, priority: 1, flow_label: 6 })));
    }

    #[test]
    fn faults_without_invitation() {
        let mut noted_modules = [Some(noted_module(0, 2, 3))];
        let mut noted_invitations = [Some(noted_assertion(2, 6))];
        let module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut [], &mut noted_invitations, &mut []);

        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(SendProcedure::new().send(&TestManagementInformationBase, &module_state, &send_request), Err(FaultExpression::NoInvitation));

        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 4, 6, None, None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(SendProcedure::new().send(&TestManagementInformationBase, &module_state, &send_request), Err(FaultExpression::NoInvitation));
    }

    #[test]
    fn sends_through_remote_ams_to_other_continuum() {
        let module_state = ModuleState::<u32>::new(0, 1, 3, &mut [], &mut [], &mut [], &mut []);
        let send_request = SendRequest::new(2, 0, 2, 5, None, None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(SendProcedure::new().send(&TestManagementInformationBase, &module_state, &send_request), Ok(PrivateMessageTransmission::RemoteAms));
    }

    #[test]
    fn enforces_authorization() {
        let mut noted_modules = [Some(noted_module(0, 2, 3)), Some(noted_module(0, 3, AUTHORIZED_ROLE_NUMBER))];
        let mut noted_invitations = [Some(noted_assertion(2, 0)), Some(noted_assertion(3, 0))];
        let module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut [], &mut noted_invitations, &mut []);
        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 3, RESTRICTED_SUBJECT_NUMBER, None, None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(SendProcedure::new().send(&TestManagementInformationBase, &module_state, &send_request), Err(FaultExpression::NotAuthorizedSender));

        let module_state = ModuleState { role_number: AUTHORIZED_ROLE_NUMBER, ..module_state };
        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, RESTRICTED_SUBJECT_NUMBER, None, None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(SendProcedure::new().send(&TestManagementInformationBase, &module_state, &send_request), Err(FaultExpression::DestinationNotAuthorizedReceiver));

        let send_request = SendRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 3, RESTRICTED_SUBJECT_NUMBER, None, None, 0, None::<&[u8]>, None).unwrap();

        assert!(SendProcedure::new().send(&TestManagementInformationBase, &module_state, &send_request).is_ok());
    }
}
