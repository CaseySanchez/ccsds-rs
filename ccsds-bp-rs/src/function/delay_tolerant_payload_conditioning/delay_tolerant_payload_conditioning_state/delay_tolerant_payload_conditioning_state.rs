use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::DataProtocolDataUnitCollector;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::OutboundDataProtocolDataUnit;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::PayloadAggregator;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ReceivedDataProtocolDataUnit;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::TopicRegistration;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;

/// CCSDS 734.2-B-1 - E1.3 Definitions of Terms
#[derive(Debug, PartialEq, Eq)]
pub struct DelayTolerantPayloadConditioningState<'a> {
    pub topic_registrations: &'a mut [Option<TopicRegistration>],
    pub payload_aggregators: &'a mut [PayloadAggregator<'a>],
    pub outbound_data_protocol_data_units: &'a mut [OutboundDataProtocolDataUnit<'a>],
    pub data_protocol_data_unit_collectors: &'a mut [DataProtocolDataUnitCollector<'a>],
    pub received_data_protocol_data_units: &'a mut [ReceivedDataProtocolDataUnit<'a>],
}

impl<'a> DelayTolerantPayloadConditioningState<'a> {
    /// CCSDS 734.2-B-1 - E1.3 Definitions of Terms
    pub fn new(
        topic_registrations: &'a mut [Option<TopicRegistration>],
        payload_aggregators: &'a mut [PayloadAggregator<'a>],
        outbound_data_protocol_data_units: &'a mut [OutboundDataProtocolDataUnit<'a>],
        data_protocol_data_unit_collectors: &'a mut [DataProtocolDataUnitCollector<'a>],
        received_data_protocol_data_units: &'a mut [ReceivedDataProtocolDataUnit<'a>],
    ) -> Self {
        Self {
            topic_registrations,
            payload_aggregators,
            outbound_data_protocol_data_units,
            data_protocol_data_unit_collectors,
            received_data_protocol_data_units,
        }
    }

    /// CCSDS 734.2-B-1 - E1.3.8 Topic Registration
    pub fn topic_registration(&self, topic_identifier: u64) -> Option<TopicRegistration> {
        self.topic_registrations.iter().flatten().find(|topic_registration| topic_registration.topic_identifier == topic_identifier).copied()
    }

    /// CCSDS 734.2-B-1 - E1.3.10 Payload Aggregator
    pub fn payload_aggregator_index(&self, destination_endpoint_identifier: &EndpointIdentifier<'_>, profile_index: usize) -> Option<usize> {
        self.payload_aggregators.iter().position(|payload_aggregator| {
            payload_aggregator.in_use && payload_aggregator.profile_index == profile_index && payload_aggregator.destination_endpoint_identifier().as_ref() == Some(destination_endpoint_identifier)
        })
    }

    /// CCSDS 734.2-B-1 - E1.3.11 Data PDU Collector
    pub fn data_protocol_data_unit_collector_index(&self, source_endpoint_identifier: &EndpointIdentifier<'_>, profile_identifier: u64) -> Option<usize> {
        self.data_protocol_data_unit_collectors.iter().position(|collector| {
            collector.in_use && collector.profile_identifier == profile_identifier && collector.source_endpoint_identifier().as_ref() == Some(source_endpoint_identifier)
        })
    }

    /// CCSDS 734.2-B-1 - E3.10.4 Payload Collection
    pub fn first_received_data_protocol_data_unit_index(&self, collector_index: usize) -> Option<usize> {
        self.received_data_protocol_data_units
            .iter()
            .enumerate()
            .filter(|(_, received)| received.in_use && received.collector_index == collector_index)
            .min_by_key(|(_, received)| received.payload_sequence_number)
            .map(|(index, _)| index)
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::TopicRegistration;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier;

    #[test]
    fn finds_a_topic_registration() {
        delay_tolerant_payload_conditioning_state!(state);

        let topic_registration = TopicRegistration {
            topic_identifier: 7,
            user_application: 1,
            elision_function: None,
        };

        state.topic_registrations[1] = Some(topic_registration);

        assert_eq!(state.topic_registration(7), Some(topic_registration));
        assert_eq!(state.topic_registration(8), None);
    }

    #[test]
    fn finds_a_payload_aggregator() {
        delay_tolerant_payload_conditioning_state!(state);

        let destination_endpoint_identifier = endpoint_identifier(b"2.1");
        let length = destination_endpoint_identifier.encode(state.payload_aggregators[1].destination_endpoint_identifier_buffer).unwrap();

        state.payload_aggregators[1].destination_endpoint_identifier_length = length;
        state.payload_aggregators[1].profile_index = 2;
        state.payload_aggregators[1].in_use = true;

        assert_eq!(state.payload_aggregator_index(&destination_endpoint_identifier, 2), Some(1));
        assert_eq!(state.payload_aggregator_index(&destination_endpoint_identifier, 1), None);
        assert_eq!(state.payload_aggregator_index(&endpoint_identifier(b"3.1"), 2), None);
    }

    #[test]
    fn finds_a_data_protocol_data_unit_collector() {
        delay_tolerant_payload_conditioning_state!(state);

        let source_endpoint_identifier = endpoint_identifier(b"1.1");
        let length = source_endpoint_identifier.encode(state.data_protocol_data_unit_collectors[0].source_endpoint_identifier_buffer).unwrap();

        state.data_protocol_data_unit_collectors[0].source_endpoint_identifier_length = length;
        state.data_protocol_data_unit_collectors[0].profile_identifier = 4;
        state.data_protocol_data_unit_collectors[0].in_use = true;

        assert_eq!(state.data_protocol_data_unit_collector_index(&source_endpoint_identifier, 4), Some(0));
        assert_eq!(state.data_protocol_data_unit_collector_index(&source_endpoint_identifier, 5), None);
    }

    #[test]
    fn finds_the_first_received_data_protocol_data_unit() {
        delay_tolerant_payload_conditioning_state!(state);

        for (index, payload_sequence_number) in [(0, 5), (1, 3), (2, 4)] {
            state.received_data_protocol_data_units[index].payload_sequence_number = payload_sequence_number;
            state.received_data_protocol_data_units[index].in_use = true;
        }

        state.received_data_protocol_data_units[2].collector_index = 1;

        assert_eq!(state.first_received_data_protocol_data_unit_index(0), Some(1));
        assert_eq!(state.first_received_data_protocol_data_unit_index(1), Some(2));
    }
}
