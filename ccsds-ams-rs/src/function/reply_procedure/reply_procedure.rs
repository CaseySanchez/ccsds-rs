pub use crate::function::PrivateMessageTransmission;
pub use crate::service::asynchronous_message_service::FaultExpression;
pub use crate::service::asynchronous_message_service::reply_request::ReplyRequest;

use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::module_state::module_state::ModuleState;
use crate::function::private_message_transmission;

/// CCSDS 735.1-B-1 - 4.3.6 Reply
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReplyProcedure;

impl ReplyProcedure {
    /// CCSDS 735.1-B-1 - 4.3.6 Reply
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.3.6 Reply
    pub fn reply<ManagementInformationBase: ModuleManagementInformationBase, Address, ApplicationData: AsRef<[u8]>>(&self, management_information_base: &ManagementInformationBase, module_state: &ModuleState<'_, Address>, reply_request: &ReplyRequest<ApplicationData>) -> Result<PrivateMessageTransmission, FaultExpression> {
        if reply_request.context == 0 {
            return Err(FaultExpression::ZeroContext);
        }

        private_message_transmission(management_information_base, module_state, reply_request.continuum_number_of_destination, reply_request.unit_number_of_destination, reply_request.module_number_of_destination, reply_request.subject_number, reply_request.priority, reply_request.flow_label)
    }
}

#[cfg(test)]
mod test {
    use crate::function::Destination;
    use crate::function::PrivateMessageTransmission;
    use crate::function::module_state::module_state::ModuleState;
    use crate::function::reply_procedure::reply_procedure::ReplyProcedure;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::reply_request::ReplyRequest;

    #[test]
    fn replies_to_inviting_module() {
        let mut noted_modules = [Some(noted_module(0, 2, 3))];
        let mut noted_invitations = [Some(noted_assertion(2, 5))];
        let module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut [], &mut noted_invitations, &mut []);

        let reply_request = ReplyRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, Some(2), 0, None::<&[u8]>, 7).unwrap();

        assert_eq!(ReplyProcedure::new().reply(&TestManagementInformationBase, &module_state, &reply_request), Ok(PrivateMessageTransmission::Local(Destination { noted_module_index: 0, delivery_vector_number: 1, priority: 4, flow_label: 2 })));

        let reply_request = ReplyRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None::<&[u8]>, 0).unwrap();

        assert_eq!(ReplyProcedure::new().reply(&TestManagementInformationBase, &module_state, &reply_request), Err(FaultExpression::ZeroContext));

        let reply_request = ReplyRequest::new(3, 0, 2, 5, None, None, 0, None::<&[u8]>, 7).unwrap();

        assert_eq!(ReplyProcedure::new().reply(&TestManagementInformationBase, &module_state, &reply_request), Ok(PrivateMessageTransmission::RemoteAms));
    }
}
