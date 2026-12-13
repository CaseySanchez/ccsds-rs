use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::Delivery;
use crate::function::bundle_protocol_agent_state::Registration;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_slot;
use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use crate::service::bundle_protocol_service::RegistrationState;
use crate::service::bundle_protocol_service::change_registration_state_request::ChangeRegistrationStateRequest;
use crate::service::bundle_protocol_service::deregister_request::DeregisterRequest;
use crate::service::bundle_protocol_service::register_request::RegisterRequest;

/// RFC 5050 - 3.1 Definitions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RegistrationProcedure;

impl RegistrationProcedure {
    /// RFC 5050 - 3.1 Definitions
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - 4.4.1 Register.request
    pub fn register<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, register_request: &RegisterRequest) -> Result<(), ProcedureError> {
        let endpoint_identifier = register_request.destination_communications_endpoint_identifier;

        if state.registration(&endpoint_identifier).is_some() {
            return Err(ProcedureError::AlreadyRegistered);
        }

        match state.registrations.iter_mut().find(|registration| registration.is_none()) {
            Some(registration) => {
                *registration = Some(Registration {
                    endpoint_identifier,
                    registration_state: RegistrationState::Passive,
                    delivery_failure_action: register_request.delivery_failure_action,
                });
            },
            None => return Err(ProcedureError::RegistrationPoolFull),
        }

        state.managed_information.registration_count += 1;

        Ok(())
    }

    /// CCSDS 734.2-B-1 - 4.4.2 Deregister.request
    pub fn deregister<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, deregister_request: &DeregisterRequest) -> Result<(), ProcedureError> {
        let endpoint_identifier = deregister_request.destination_communications_endpoint_identifier;

        match state.registrations.iter_mut().find(|registration| registration.is_some_and(|registration| registration.endpoint_identifier == endpoint_identifier)) {
            Some(registration) => {
                *registration = None;

                Ok(())
            },
            None => Err(ProcedureError::NotRegistered),
        }
    }

    /// CCSDS 734.2-B-1 - 4.4.3 ChangeRegistrationState.request
    pub fn change_registration_state<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, change_registration_state_request: &ChangeRegistrationStateRequest) -> Result<(), ProcedureError> {
        let endpoint_identifier = change_registration_state_request.destination_communications_endpoint_identifier;
        let registration_state = change_registration_state_request.registration_state;

        match state.registration_mut(&endpoint_identifier) {
            Some(registration) => registration.registration_state = registration_state,
            None => return Err(ProcedureError::NotRegistered),
        }

        if registration_state == RegistrationState::Active {
            for index in 0..state.stored_bundles.len() {
                let deliverable = match decode_slot(state.stored_bundles, index) {
                    Ok(bundle) => match bundle.primary_bundle_block.destination_endpoint_identifier() {
                        Ok(destination) => InterplanetaryNetworkEndpointIdentifier::from_endpoint_identifier(&destination) == Ok(endpoint_identifier),
                        Err(_) => false,
                    },
                    Err(_) => false,
                };

                if deliverable
                    && let Some(bundle_state) = &mut state.stored_bundles[index].state
                    && bundle_state.delivery == Delivery::Deferred
                {
                    bundle_state.delivery = Delivery::Pending;
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_protocol_agent_state::Delivery;
    use crate::function::registration_procedure::registration_procedure::RegistrationProcedure;
    use crate::function::test::TestBundle;
    use crate::function::test::agent_state;
    use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
    use crate::service::bundle_protocol_service::DeliveryFailureAction;
    use crate::service::bundle_protocol_service::RegistrationState;
    use crate::service::bundle_protocol_service::change_registration_state_request::ChangeRegistrationStateRequest;
    use crate::service::bundle_protocol_service::deregister_request::DeregisterRequest;
    use crate::service::bundle_protocol_service::register_request::RegisterRequest;

    fn endpoint_identifier() -> InterplanetaryNetworkEndpointIdentifier {
        InterplanetaryNetworkEndpointIdentifier::new(3, 1).unwrap()
    }

    #[test]
    fn registers_in_the_passive_state() {
        agent_state!(state, 1);

        RegistrationProcedure::new().register(&mut state, &RegisterRequest::new(DeliveryFailureAction::Defer, endpoint_identifier())).unwrap();

        let registration = state.registration(&endpoint_identifier()).unwrap();

        assert_eq!(registration.registration_state, RegistrationState::Passive);
        assert_eq!(registration.delivery_failure_action, DeliveryFailureAction::Defer);
        assert_eq!(state.managed_information.registration_count, 1);
    }

    #[test]
    fn rejects_a_duplicate_registration() {
        agent_state!(state, 1);
        let register_request = RegisterRequest::new(DeliveryFailureAction::Defer, endpoint_identifier());

        RegistrationProcedure::new().register(&mut state, &register_request).unwrap();

        assert_eq!(RegistrationProcedure::new().register(&mut state, &register_request), Err(ProcedureError::AlreadyRegistered));
    }

    #[test]
    fn rejects_a_registration_when_the_pool_is_full() {
        agent_state!(state, 1);

        for service_number in 0..4 {
            RegistrationProcedure::new().register(&mut state, &RegisterRequest::new(DeliveryFailureAction::Defer, InterplanetaryNetworkEndpointIdentifier::new(3, service_number).unwrap())).unwrap();
        }

        assert_eq!(
            RegistrationProcedure::new().register(&mut state, &RegisterRequest::new(DeliveryFailureAction::Defer, InterplanetaryNetworkEndpointIdentifier::new(3, 9).unwrap())),
            Err(ProcedureError::RegistrationPoolFull)
        );
    }

    #[test]
    fn deregisters() {
        agent_state!(state, 1);

        RegistrationProcedure::new().register(&mut state, &RegisterRequest::new(DeliveryFailureAction::Defer, endpoint_identifier())).unwrap();
        RegistrationProcedure::new().deregister(&mut state, &DeregisterRequest::new(endpoint_identifier())).unwrap();

        assert!(state.registration(&endpoint_identifier()).is_none());
        assert_eq!(RegistrationProcedure::new().deregister(&mut state, &DeregisterRequest::new(endpoint_identifier())), Err(ProcedureError::NotRegistered));
    }

    #[test]
    fn activation_makes_deferred_bundles_pending() {
        agent_state!(state, 1);
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.delivery = Delivery::Deferred;

        let index = TestBundle::new(0, b"data").store(&mut state, bundle_state).unwrap();

        RegistrationProcedure::new().register(&mut state, &RegisterRequest::new(DeliveryFailureAction::Defer, endpoint_identifier())).unwrap();
        RegistrationProcedure::new().change_registration_state(&mut state, &ChangeRegistrationStateRequest::new(endpoint_identifier(), RegistrationState::Active)).unwrap();

        assert_eq!(state.bundle_state(index).unwrap().delivery, Delivery::Pending);
    }

    #[test]
    fn rejects_changing_an_unknown_registration() {
        agent_state!(state, 1);

        assert_eq!(
            RegistrationProcedure::new().change_registration_state(&mut state, &ChangeRegistrationStateRequest::new(endpoint_identifier(), RegistrationState::Active)),
            Err(ProcedureError::NotRegistered)
        );
    }
}
