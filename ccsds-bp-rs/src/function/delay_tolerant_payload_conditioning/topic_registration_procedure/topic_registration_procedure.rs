use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::TopicRegistration;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;
use crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest;
use crate::service::delay_tolerant_payload_conditioning_service::unregister_request::UnregisterRequest;

/// CCSDS 734.2-B-1 - E3.2 Registration Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TopicRegistrationProcedure;

impl TopicRegistrationProcedure {
    /// CCSDS 734.2-B-1 - E3.2 Registration Procedures
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - E3.2.1 Register
    pub fn register(&self, state: &mut DelayTolerantPayloadConditioningState<'_>, register_request: &RegisterRequest) -> Result<(), DelayTolerantPayloadConditioningProcedureError> {
        let topic_registration = TopicRegistration {
            topic_identifier: register_request.topic_identifier,
            user_application: register_request.user_application,
            elision_function: register_request.elision_function,
        };

        if let Some(slot) = state.topic_registrations.iter_mut().find(|slot| slot.is_some_and(|registered| registered.topic_identifier == register_request.topic_identifier)) {
            if slot.is_some_and(|registered| registered.user_application != register_request.user_application) {
                return Err(DelayTolerantPayloadConditioningProcedureError::TopicRegisteredToAnotherUserApplication);
            }

            *slot = Some(topic_registration);

            return Ok(());
        }

        match state.topic_registrations.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => {
                *slot = Some(topic_registration);

                Ok(())
            },
            None => Err(DelayTolerantPayloadConditioningProcedureError::TopicRegistrationPoolFull),
        }
    }

    /// CCSDS 734.2-B-1 - E3.2.2 Unregister
    pub fn unregister(&self, state: &mut DelayTolerantPayloadConditioningState<'_>, unregister_request: &UnregisterRequest) {
        for slot in state.topic_registrations.iter_mut() {
            if slot.is_some_and(|registered| registered.topic_identifier == unregister_request.topic_identifier) {
                *slot = None;
            }
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::topic_registration_procedure::topic_registration_procedure::TopicRegistrationProcedure;
    use crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest;
    use crate::service::delay_tolerant_payload_conditioning_service::unregister_request::UnregisterRequest;

    #[test]
    fn registers_a_user_application_for_a_topic() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = TopicRegistrationProcedure::new();

        assert_eq!(procedure.register(&mut state, &RegisterRequest::new(1, 7, Some(9))), Ok(()));
        assert_eq!(state.topic_registration(7).unwrap().user_application, 1);
        assert_eq!(state.topic_registration(7).unwrap().elision_function, Some(9));
    }

    #[test]
    fn relinks_the_elision_function_of_the_same_user_application() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = TopicRegistrationProcedure::new();

        procedure.register(&mut state, &RegisterRequest::new(1, 7, Some(9))).unwrap();

        assert_eq!(procedure.register(&mut state, &RegisterRequest::new(1, 7, None)), Ok(()));
        assert_eq!(state.topic_registration(7).unwrap().elision_function, None);
        assert_eq!(state.topic_registrations.iter().flatten().count(), 1);
    }

    #[test]
    fn rejects_a_topic_registered_to_another_user_application() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = TopicRegistrationProcedure::new();

        procedure.register(&mut state, &RegisterRequest::new(1, 7, None)).unwrap();

        assert_eq!(procedure.register(&mut state, &RegisterRequest::new(2, 7, None)), Err(DelayTolerantPayloadConditioningProcedureError::TopicRegisteredToAnotherUserApplication));
        assert_eq!(state.topic_registration(7).unwrap().user_application, 1);
    }

    #[test]
    fn rejects_a_registration_when_the_pool_is_full() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = TopicRegistrationProcedure::new();

        for topic_identifier in 0..4 {
            procedure.register(&mut state, &RegisterRequest::new(1, topic_identifier, None)).unwrap();
        }

        assert_eq!(procedure.register(&mut state, &RegisterRequest::new(1, 4, None)), Err(DelayTolerantPayloadConditioningProcedureError::TopicRegistrationPoolFull));
    }

    #[test]
    fn unregisters_a_topic() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = TopicRegistrationProcedure::new();

        procedure.register(&mut state, &RegisterRequest::new(1, 7, Some(9))).unwrap();
        procedure.unregister(&mut state, &UnregisterRequest::new(7));
        procedure.unregister(&mut state, &UnregisterRequest::new(8));

        assert_eq!(state.topic_registration(7), None);
        assert_eq!(procedure.register(&mut state, &RegisterRequest::new(2, 7, None)), Ok(()));
    }
}
