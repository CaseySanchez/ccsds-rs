use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
use crate::function::delay_tolerant_payload_conditioning::ElisionFunction;
use crate::function::delay_tolerant_payload_conditioning::TransmissionProfile;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ApplicationDataItemList;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ApplicationDataItemRecords;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;
use crate::function::delay_tolerant_payload_conditioning::transmission_profile_index;
use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;

/// CCSDS 734.2-B-1 - E3.3 Transmission Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PayloadAggregationProcedure;

impl PayloadAggregationProcedure {
    /// CCSDS 734.2-B-1 - E3.3 Transmission Procedures
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - E3.3 Transmission Procedures
    pub fn aggregate<Elision: ElisionFunction, ApplicationDataItem: AsRef<[u8]>>(
        &self,
        state: &mut DelayTolerantPayloadConditioningState<'_>,
        transmission_profiles: &[TransmissionProfile<'_>],
        send_request: &SendRequest<'_, ApplicationDataItem>,
        now: u64,
        elision: &mut Elision,
    ) -> Result<Option<usize>, DelayTolerantPayloadConditioningProcedureError> {
        let profile_index = match transmission_profile_index(transmission_profiles, send_request.profile_identifier) {
            Ok(profile_index) => profile_index,
            Err(error) => return Err(error),
        };

        let transmission_profile = transmission_profiles[profile_index];

        let payload_aggregator_index = match state.payload_aggregator_index(&send_request.destination_endpoint_identifier, profile_index) {
            Some(payload_aggregator_index) => payload_aggregator_index,
            None => match Self::instantiate(state, &transmission_profile, send_request, profile_index, now) {
                Ok(payload_aggregator_index) => payload_aggregator_index,
                Err(error) => return Err(error),
            },
        };

        let topic_registration = state.topic_registration(send_request.topic_identifier);
        let payload_aggregator = &mut state.payload_aggregators[payload_aggregator_index];
        let record_start = payload_aggregator.payload_length;

        let record_length = match ApplicationDataItemRecords::encode(send_request.topic_identifier, send_request.application_data_item.as_ref(), &mut payload_aggregator.payload_buffer[record_start..]) {
            Some(record_length) => record_length,
            None => return Err(DelayTolerantPayloadConditioningProcedureError::PayloadBufferFull),
        };

        payload_aggregator.payload_length += record_length;

        if let Some(topic_registration) = topic_registration
            && let Some(elision_function) = topic_registration.elision_function
        {
            let mut application_data_items = ApplicationDataItemList::new(send_request.topic_identifier, payload_aggregator.payload_buffer, payload_aggregator.payload_length);

            elision.elide(elision_function, &mut application_data_items);

            payload_aggregator.payload_length = application_data_items.payload_length;
        }

        let optimization_service_requested = transmission_profile.aggregation_size_limit != 0 && transmission_profile.aggregation_time_limit != 0;

        if !optimization_service_requested || payload_aggregator.payload_size() > transmission_profile.aggregation_size_limit {
            return Ok(Some(payload_aggregator_index));
        }

        Ok(None)
    }

    /// CCSDS 734.2-B-1 - E3.3.2 Payload Aggregator Instantiation
    fn instantiate<ApplicationDataItem>(
        state: &mut DelayTolerantPayloadConditioningState<'_>,
        transmission_profile: &TransmissionProfile<'_>,
        send_request: &SendRequest<'_, ApplicationDataItem>,
        profile_index: usize,
        now: u64,
    ) -> Result<usize, DelayTolerantPayloadConditioningProcedureError> {
        let payload_aggregator_index = match state.payload_aggregators.iter().position(|payload_aggregator| !payload_aggregator.in_use) {
            Some(payload_aggregator_index) => payload_aggregator_index,
            None => return Err(DelayTolerantPayloadConditioningProcedureError::PayloadAggregatorPoolFull),
        };

        let payload_aggregator = &mut state.payload_aggregators[payload_aggregator_index];

        let destination_endpoint_identifier_length = match send_request.destination_endpoint_identifier.encode(payload_aggregator.destination_endpoint_identifier_buffer) {
            Ok(length) => length,
            Err(_) => return Err(DelayTolerantPayloadConditioningProcedureError::EndpointIdentifierBufferTooSmall),
        };

        payload_aggregator.destination_endpoint_identifier_length = destination_endpoint_identifier_length;
        payload_aggregator.profile_index = profile_index;
        payload_aggregator.payload_counter = 1;
        payload_aggregator.payload_length = 0;
        payload_aggregator.aggregation_deadline = now.saturating_add(transmission_profile.aggregation_time_limit);
        payload_aggregator.in_use = true;

        Ok(payload_aggregator_index)
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
    use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::TopicRegistration;
    use crate::function::delay_tolerant_payload_conditioning::payload_aggregation_procedure::payload_aggregation_procedure::PayloadAggregationProcedure;
    use crate::function::delay_tolerant_payload_conditioning::test::OPTIMIZATION;
    use crate::function::delay_tolerant_payload_conditioning::test::TRANSPORT;
    use crate::function::delay_tolerant_payload_conditioning::test::TestElisionFunction;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier;
    use crate::function::delay_tolerant_payload_conditioning::test::transmission_profiles;
    use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;

    #[test]
    fn instantiates_a_payload_aggregator() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let send_request = SendRequest::new(b"abc", 7, endpoint_identifier(b"2.1"), OPTIMIZATION);

        assert_eq!(PayloadAggregationProcedure::new().aggregate(&mut state, &transmission_profiles(), &send_request, 5, &mut elision), Ok(None));
        assert_eq!(state.payload_aggregator_index(&endpoint_identifier(b"2.1"), 1), Some(0));
        assert_eq!(state.payload_aggregators[0].payload_counter, 1);
        assert_eq!(state.payload_aggregators[0].aggregation_deadline, 15);
        assert_eq!(state.payload_aggregators[0].payload_size(), 3);
        assert_eq!(elision.invocations, 0);
    }

    #[test]
    fn completes_a_payload_exceeding_the_aggregation_size_limit() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let procedure = PayloadAggregationProcedure::new();
        let transmission_profiles = transmission_profiles();

        assert_eq!(procedure.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"abcd", 7, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision), Ok(None));
        assert_eq!(procedure.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"efgh", 8, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision), Ok(None));
        assert_eq!(procedure.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"i", 7, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision), Ok(Some(0)));
    }

    #[test]
    fn completes_a_payload_without_optimization_service() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let send_request = SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), TRANSPORT);

        assert_eq!(PayloadAggregationProcedure::new().aggregate(&mut state, &transmission_profiles(), &send_request, 5, &mut elision), Ok(Some(0)));
    }

    #[test]
    fn invokes_the_elision_function_of_the_topic() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let procedure = PayloadAggregationProcedure::new();
        let transmission_profiles = transmission_profiles();

        state.topic_registrations[0] = Some(TopicRegistration {
            topic_identifier: 7,
            user_application: 1,
            elision_function: Some(3),
        });

        procedure.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"abcd", 7, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision).unwrap();
        procedure.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"efgh", 8, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision).unwrap();

        assert_eq!(procedure.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"ijkl", 7, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision), Ok(None));
        assert_eq!(elision.invocations, 2);
        assert_eq!(state.payload_aggregators[0].payload_size(), 8);
    }

    #[test]
    fn rejects_an_unknown_transmission_profile() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let send_request = SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), 9);

        assert_eq!(PayloadAggregationProcedure::new().aggregate(&mut state, &transmission_profiles(), &send_request, 5, &mut elision), Err(DelayTolerantPayloadConditioningProcedureError::UnknownTransmissionProfile));
    }

    #[test]
    fn rejects_a_payload_aggregator_when_the_pool_is_full() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let procedure = PayloadAggregationProcedure::new();
        let transmission_profiles = transmission_profiles();

        procedure.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision).unwrap();
        procedure.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"a", 7, endpoint_identifier(b"3.1"), OPTIMIZATION), 5, &mut elision).unwrap();

        assert_eq!(
            procedure.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"a", 7, endpoint_identifier(b"4.1"), OPTIMIZATION), 5, &mut elision),
            Err(DelayTolerantPayloadConditioningProcedureError::PayloadAggregatorPoolFull)
        );
    }

    #[test]
    fn rejects_an_application_data_item_exceeding_the_payload_buffer() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let send_request = SendRequest::new(&[0u8; 120], 7, endpoint_identifier(b"2.1"), OPTIMIZATION);

        assert_eq!(PayloadAggregationProcedure::new().aggregate(&mut state, &transmission_profiles(), &send_request, 5, &mut elision), Err(DelayTolerantPayloadConditioningProcedureError::PayloadBufferFull));
    }
}
