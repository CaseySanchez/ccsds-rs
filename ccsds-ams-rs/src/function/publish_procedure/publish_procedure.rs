pub use crate::function::Destination;
pub use crate::service::asynchronous_message_service::FaultExpression;
pub use crate::service::asynchronous_message_service::publish_request::PublishRequest;

use crate::function::applicable_assertion;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::module_state::module_state::ModuleState;

/// CCSDS 735.1-B-1 - 4.3.2 Publish
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PublishProcedure;

impl PublishProcedure {
    /// CCSDS 735.1-B-1 - 4.3.2 Publish
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.3.2 Publish
    pub fn publish<'s, ManagementInformationBase: ModuleManagementInformationBase, Address, ApplicationData: AsRef<[u8]>>(&self, management_information_base: &'s ManagementInformationBase, module_state: &'s ModuleState<'_, Address>, publish_request: &PublishRequest<ApplicationData>) -> Result<impl Iterator<Item = Destination> + 's, FaultExpression> {
        let subject_number = publish_request.subject_number;
        let priority = publish_request.priority;
        let flow_label = publish_request.flow_label;

        if !management_information_base.is_authorized_sender(subject_number, Some(module_state.role_number)) {
            return Err(FaultExpression::NotAuthorizedSender);
        }

        let destinations = module_state.noted_modules.iter().enumerate().filter_map(move |(noted_module_index, entry)| {
            let noted_module = match entry {
                Some(noted_module) => noted_module,
                None => return None,
            };

            if !management_information_base.is_authorized_receiver(subject_number, Some(noted_module.role_number)) {
                return None;
            }

            applicable_assertion(management_information_base, module_state.noted_subscriptions, noted_module.unit_number, noted_module.module_number, subject_number, true, module_state.unit_number, module_state.role_number).map(|noted_subscription| Destination {
                noted_module_index,
                delivery_vector_number: noted_subscription.delivery_vector_number,
                priority: priority.unwrap_or(noted_subscription.priority),
                flow_label: flow_label.unwrap_or(noted_subscription.flow_label),
            })
        });

        Ok(destinations)
    }
}

#[cfg(test)]
mod test {
    use crate::function::Destination;
    use crate::function::module_state::NotedAssertion;
    use crate::function::module_state::module_state::ModuleState;
    use crate::function::publish_procedure::publish_procedure::PublishProcedure;
    use crate::function::test::AUTHORIZED_ROLE_NUMBER;
    use crate::function::test::RESTRICTED_SUBJECT_NUMBER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::publish_request::PublishRequest;

    #[test]
    fn publishes_to_each_subscribing_module_once() {
        let mut noted_modules = [Some(noted_module(0, 2, 3)), Some(noted_module(0, 3, 3)), None, Some(noted_module(0, 4, 3))];
        let mut noted_subscriptions = [Some(noted_assertion(2, 5)), Some(noted_assertion(2, 0)), Some(noted_assertion(3, 6)), Some(noted_assertion(4, 0))];
        let module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut noted_subscriptions, &mut [], &mut []);
        let publish_request = PublishRequest::new(5, None, Some(1), 0, None::<&[u8]>, None).unwrap();

        let mut destinations = PublishProcedure::new().publish(&TestManagementInformationBase, &module_state, &publish_request).unwrap();

        assert_eq!(destinations.next(), Some(Destination { noted_module_index: 0, delivery_vector_number: 1, priority: 4, flow_label: 1 }));
        assert_eq!(destinations.next(), Some(Destination { noted_module_index: 3, delivery_vector_number: 1, priority: 4, flow_label: 1 }));
        assert_eq!(destinations.next(), None);
    }

    #[test]
    fn excludes_subscriptions_whose_domain_excludes_the_module() {
        let mut noted_modules = [Some(noted_module(0, 2, 3))];
        let mut noted_subscriptions = [Some(NotedAssertion { role_number: 7, ..noted_assertion(2, 5) })];
        let module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut noted_subscriptions, &mut [], &mut []);
        let publish_request = PublishRequest::new(5, None, None, 0, None::<&[u8]>, None).unwrap();

        assert_eq!(PublishProcedure::new().publish(&TestManagementInformationBase, &module_state, &publish_request).unwrap().count(), 0);
    }

    #[test]
    fn enforces_authorization() {
        let mut noted_modules = [Some(noted_module(0, 2, 3)), Some(noted_module(0, 3, AUTHORIZED_ROLE_NUMBER))];
        let mut noted_subscriptions = [Some(noted_assertion(2, 0)), Some(noted_assertion(3, 0))];
        let publish_request = PublishRequest::new(RESTRICTED_SUBJECT_NUMBER, Some(2), None, 0, None::<&[u8]>, None).unwrap();

        let unauthorized_module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut noted_subscriptions, &mut [], &mut []);

        assert_eq!(PublishProcedure::new().publish(&TestManagementInformationBase, &unauthorized_module_state, &publish_request).err(), Some(FaultExpression::NotAuthorizedSender));

        let authorized_module_state = ModuleState { role_number: AUTHORIZED_ROLE_NUMBER, ..unauthorized_module_state };
        let mut destinations = PublishProcedure::new().publish(&TestManagementInformationBase, &authorized_module_state, &publish_request).unwrap();

        assert_eq!(destinations.next(), Some(Destination { noted_module_index: 1, delivery_vector_number: 1, priority: 2, flow_label: 6 }));
        assert_eq!(destinations.next(), None);
    }
}
