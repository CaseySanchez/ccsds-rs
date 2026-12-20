pub use crate::function::PrivateMessageTransmission;
pub use crate::service::asynchronous_message_service::FaultExpression;
pub use crate::service::asynchronous_message_service::query_request::QueryRequest;

use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::module_state::module_state::ModuleState;
use crate::function::private_message_transmission;

/// CCSDS 735.1-B-1 - 4.3.5 Query
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QueryProcedure;

impl QueryProcedure {
    /// CCSDS 735.1-B-1 - 4.3.5 Query
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.3.5 Query
    pub fn query<ManagementInformationBase: ModuleManagementInformationBase, Address, ApplicationData: AsRef<[u8]>>(&self, management_information_base: &ManagementInformationBase, module_state: &ModuleState<'_, Address>, query_request: &QueryRequest<ApplicationData>) -> Result<PrivateMessageTransmission, FaultExpression> {
        if query_request.context == 0 {
            return Err(FaultExpression::ZeroContext);
        }

        if module_state.is_pending_query(query_request.context) {
            return Err(FaultExpression::DuplicateContext);
        }

        private_message_transmission(management_information_base, module_state, query_request.continuum_number_of_destination, query_request.unit_number_of_destination, query_request.module_number_of_destination, query_request.subject_number, query_request.priority, query_request.flow_label)
    }
}

#[cfg(test)]
mod test {
    use crate::function::Destination;
    use crate::function::PrivateMessageTransmission;
    use crate::function::module_state::PendingQuery;
    use crate::function::module_state::module_state::ModuleState;
    use crate::function::query_procedure::query_procedure::QueryProcedure;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::query_request::QueryRequest;

    #[test]
    fn queries_inviting_module() {
        let mut noted_modules = [Some(noted_module(0, 2, 3))];
        let mut noted_invitations = [Some(noted_assertion(2, 0))];
        let mut pending_queries = [Some(PendingQuery { context: 8, deadline: None })];
        let module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut [], &mut noted_invitations, &mut pending_queries);

        let query_request = QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None::<&[u8]>, None, 7).unwrap();

        assert_eq!(QueryProcedure::new().query(&TestManagementInformationBase, &module_state, &query_request), Ok(PrivateMessageTransmission::Local(Destination { noted_module_index: 0, delivery_vector_number: 1, priority: 4, flow_label: 6 })));

        let query_request = QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None::<&[u8]>, None, 0).unwrap();

        assert_eq!(QueryProcedure::new().query(&TestManagementInformationBase, &module_state, &query_request), Err(FaultExpression::ZeroContext));

        let query_request = QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, None, None, 0, None::<&[u8]>, None, 8).unwrap();

        assert_eq!(QueryProcedure::new().query(&TestManagementInformationBase, &module_state, &query_request), Err(FaultExpression::DuplicateContext));

        let query_request = QueryRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 3, 5, None, None, 0, None::<&[u8]>, None, 9).unwrap();

        assert_eq!(QueryProcedure::new().query(&TestManagementInformationBase, &module_state, &query_request), Err(FaultExpression::NoInvitation));
    }
}
