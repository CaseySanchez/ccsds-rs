use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::Delivery;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_slot;
use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use crate::service::bundle_protocol_service::RegistrationState;

/// RFC 5050 - 5.16 Polling
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PollingProcedure;

impl PollingProcedure {
    /// RFC 5050 - 5.16 Polling
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.16 Polling
    pub fn poll<Neighbor: Copy>(&self, state: &BundleProtocolAgentState<'_, Neighbor>, endpoint_identifier: &InterplanetaryNetworkEndpointIdentifier) -> Result<Option<usize>, ProcedureError> {
        match state.registration(endpoint_identifier) {
            Some(registration) if registration.registration_state == RegistrationState::Passive => {},
            Some(_) => return Err(ProcedureError::RegistrationNotPassive),
            None => return Err(ProcedureError::NotRegistered),
        }

        let deliverable = (0..state.stored_bundles.len()).filter(|index| {
            let deferred = match &state.stored_bundles[*index].state {
                Some(bundle_state) => bundle_state.delivery == Delivery::Deferred,
                None => false,
            };

            deferred
                && match decode_slot(state.stored_bundles, *index) {
                    Ok(bundle) => match bundle.primary_bundle_block.destination_endpoint_identifier() {
                        Ok(destination) => InterplanetaryNetworkEndpointIdentifier::from_endpoint_identifier(&destination) == Ok(*endpoint_identifier),
                        Err(_) => false,
                    },
                    Err(_) => false,
                }
        });

        Ok(deliverable.min_by_key(|index| match &state.stored_bundles[*index].state {
            Some(bundle_state) => bundle_state.reception_number,
            None => u64::MAX,
        }))
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_protocol_agent_state::Delivery;
    use crate::function::bundle_protocol_agent_state::Registration;
    use crate::function::polling_procedure::polling_procedure::PollingProcedure;
    use crate::function::test::TestBundle;
    use crate::function::test::agent_state;
    use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
    use crate::service::bundle_protocol_service::DeliveryFailureAction;
    use crate::service::bundle_protocol_service::RegistrationState;

    fn deferred(reception_number: u64) -> BundleState<u8> {
        let mut bundle_state = BundleState::new(None, reception_number);

        bundle_state.delivery = Delivery::Deferred;

        bundle_state
    }

    fn register(registration_state: RegistrationState) -> Option<Registration> {
        Some(Registration {
            endpoint_identifier: InterplanetaryNetworkEndpointIdentifier::new(3, 1).unwrap(),
            registration_state,
            delivery_failure_action: DeliveryFailureAction::Defer,
        })
    }

    #[test]
    fn selects_the_least_recently_received_bundle() {
        agent_state!(state, 3);
        state.registrations[0] = register(RegistrationState::Passive);

        TestBundle::new(0, b"late").store(&mut state, deferred(5)).unwrap();

        let earliest = TestBundle::new(0, b"early").store(&mut state, deferred(2)).unwrap();

        TestBundle::new(0, b"none").store(&mut state, BundleState::new(None, 1)).unwrap();

        assert_eq!(PollingProcedure::new().poll(&state, &InterplanetaryNetworkEndpointIdentifier::new(3, 1).unwrap()), Ok(Some(earliest)));
    }

    #[test]
    fn finds_nothing_without_deferred_bundles() {
        agent_state!(state, 1);
        state.registrations[0] = register(RegistrationState::Passive);

        assert_eq!(PollingProcedure::new().poll(&state, &InterplanetaryNetworkEndpointIdentifier::new(3, 1).unwrap()), Ok(None));
    }

    #[test]
    fn rejects_an_active_registration() {
        agent_state!(state, 1);
        state.registrations[0] = register(RegistrationState::Active);

        assert_eq!(PollingProcedure::new().poll(&state, &InterplanetaryNetworkEndpointIdentifier::new(3, 1).unwrap()), Err(ProcedureError::RegistrationNotPassive));
    }

    #[test]
    fn rejects_an_unknown_registration() {
        agent_state!(state, 1);

        assert_eq!(PollingProcedure::new().poll(&state, &InterplanetaryNetworkEndpointIdentifier::new(3, 1).unwrap()), Err(ProcedureError::NotRegistered));
    }
}
