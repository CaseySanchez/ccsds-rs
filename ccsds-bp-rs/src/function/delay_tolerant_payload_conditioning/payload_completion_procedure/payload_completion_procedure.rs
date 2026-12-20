use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
use crate::function::delay_tolerant_payload_conditioning::TransmissionProfile;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ApplicationDataItemRecords;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnitError;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::ProtocolDataUnitType;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::data_item_block::DataItemBlock;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit_header::DelayTolerantPayloadConditioningProtocolDataUnitHeader;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::topic_block::TopicBlock;

/// CCSDS 734.2-B-1 - E3.4 Payload Completion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PayloadCompletionProcedure;

impl PayloadCompletionProcedure {
    /// CCSDS 734.2-B-1 - E3.4 Payload Completion
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - E3.4 Payload Completion
    pub fn complete(
        &self,
        state: &mut DelayTolerantPayloadConditioningState<'_>,
        transmission_profiles: &[TransmissionProfile<'_>],
        payload_aggregator_index: usize,
        now: u64,
    ) -> Result<Option<usize>, DelayTolerantPayloadConditioningProcedureError> {
        let payload_aggregator = &mut state.payload_aggregators[payload_aggregator_index];
        let transmission_profile = transmission_profiles[payload_aggregator.profile_index];

        if payload_aggregator.payload_length == 0 {
            payload_aggregator.aggregation_deadline = now.saturating_add(transmission_profile.aggregation_time_limit);

            return Ok(None);
        }

        let outbound_index = match state.outbound_data_protocol_data_units.iter().position(|outbound| !outbound.in_use) {
            Some(outbound_index) => outbound_index,
            None => return Err(DelayTolerantPayloadConditioningProcedureError::OutboundDataProtocolDataUnitPoolFull),
        };

        let outbound = &mut state.outbound_data_protocol_data_units[outbound_index];

        let payload_sequence_number = match transmission_profile.retransmission_limit {
            0 => 0,
            _ => payload_aggregator.payload_counter,
        };

        let header = DelayTolerantPayloadConditioningProtocolDataUnitHeader::new(ProtocolDataUnitType::Data, transmission_profile.profile_identifier, payload_sequence_number);
        let payload = &payload_aggregator.payload_buffer[..payload_aggregator.payload_length];
        let encoded = Self::encode(&header, payload, outbound.buffer);

        payload_aggregator.payload_length = 0;
        payload_aggregator.aggregation_deadline = now.saturating_add(transmission_profile.aggregation_time_limit);

        let length = match encoded {
            Ok(length) => length,
            Err(_) => return Err(DelayTolerantPayloadConditioningProcedureError::OutboundDataProtocolDataUnitBufferTooSmall),
        };

        outbound.length = length;
        outbound.payload_aggregator_index = payload_aggregator_index;
        outbound.payload_sequence_number = payload_sequence_number;
        outbound.transmission_count = 0;
        outbound.acknowledgment_deadline = 0;
        outbound.in_use = true;

        if transmission_profile.retransmission_limit != 0 {
            payload_aggregator.payload_counter += 1;
        }

        Ok(Some(outbound_index))
    }

    /// CCSDS 734.2-B-1 - E3.4 Payload Completion
    fn encode(header: &DelayTolerantPayloadConditioningProtocolDataUnitHeader, payload: &[u8], buffer: &mut [u8]) -> Result<usize, DelayTolerantPayloadConditioningProtocolDataUnitError> {
        let mut length = match header.encode(buffer) {
            Ok(length) => length,
            Err(error) => return Err(error),
        };

        for (index, record) in ApplicationDataItemRecords::new(payload).enumerate() {
            let topic_identifier = record.topic_identifier;

            if ApplicationDataItemRecords::new(payload).take(index).any(|earlier| earlier.topic_identifier == topic_identifier) {
                continue;
            }

            let payload_record_count = ApplicationDataItemRecords::new(payload).filter(|record| record.topic_identifier == topic_identifier).count() as u64;

            match TopicBlock::encode_header(topic_identifier, payload_record_count, &mut buffer[length..]) {
                Ok(topic_block_header_length) => length += topic_block_header_length,
                Err(error) => return Err(error),
            }

            for record in ApplicationDataItemRecords::new(payload).filter(|record| record.topic_identifier == topic_identifier) {
                match DataItemBlock::new(record.application_data_item).encode(&mut buffer[length..]) {
                    Ok(data_item_block_length) => length += data_item_block_length,
                    Err(error) => return Err(error),
                }
            }
        }

        Ok(length)
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
    use crate::function::delay_tolerant_payload_conditioning::payload_aggregation_procedure::payload_aggregation_procedure::PayloadAggregationProcedure;
    use crate::function::delay_tolerant_payload_conditioning::payload_completion_procedure::payload_completion_procedure::PayloadCompletionProcedure;
    use crate::function::delay_tolerant_payload_conditioning::test::OPTIMIZATION;
    use crate::function::delay_tolerant_payload_conditioning::test::TRANSPORT;
    use crate::function::delay_tolerant_payload_conditioning::test::TestElisionFunction;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier;
    use crate::function::delay_tolerant_payload_conditioning::test::transmission_profiles;
    use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;

    #[test]
    fn issues_a_data_protocol_data_unit_grouped_by_topic() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let transmission_profiles = transmission_profiles();
        let aggregation = PayloadAggregationProcedure::new();

        aggregation.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision).unwrap();
        aggregation.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"bc", 8, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision).unwrap();
        aggregation.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"d", 7, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision).unwrap();

        assert_eq!(PayloadCompletionProcedure::new().complete(&mut state, &transmission_profiles, 0, 6), Ok(Some(0)));

        let outbound = &state.outbound_data_protocol_data_units[0];

        assert_eq!(&outbound.buffer[..outbound.length], &[0b0000_0000, 2, 0, 7, 2, 1, b'a', 1, b'd', 8, 1, 2, b'b', b'c']);
        assert_eq!(outbound.payload_sequence_number, 0);
        assert_eq!(state.payload_aggregators[0].payload_length, 0);
        assert_eq!(state.payload_aggregators[0].payload_counter, 1);
        assert_eq!(state.payload_aggregators[0].aggregation_deadline, 16);
    }

    #[test]
    fn numbers_transport_payloads() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let transmission_profiles = transmission_profiles();
        let aggregation = PayloadAggregationProcedure::new();
        let completion = PayloadCompletionProcedure::new();

        aggregation.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), TRANSPORT), 5, &mut elision).unwrap();
        completion.complete(&mut state, &transmission_profiles, 0, 5).unwrap();
        aggregation.aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"b", 7, endpoint_identifier(b"2.1"), TRANSPORT), 5, &mut elision).unwrap();
        completion.complete(&mut state, &transmission_profiles, 0, 5).unwrap();

        assert_eq!(state.outbound_data_protocol_data_units[0].payload_sequence_number, 1);
        assert_eq!(state.outbound_data_protocol_data_units[1].payload_sequence_number, 2);
        assert_eq!(state.payload_aggregators[0].payload_counter, 3);
    }

    #[test]
    fn discards_an_empty_payload() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let transmission_profiles = transmission_profiles();
        let completion = PayloadCompletionProcedure::new();

        PayloadAggregationProcedure::new().aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision).unwrap();
        completion.complete(&mut state, &transmission_profiles, 0, 5).unwrap();

        assert_eq!(completion.complete(&mut state, &transmission_profiles, 0, 15), Ok(None));
        assert_eq!(state.payload_aggregators[0].aggregation_deadline, 25);
        assert_eq!(state.outbound_data_protocol_data_units.iter().filter(|outbound| outbound.in_use).count(), 1);
    }

    #[test]
    fn rejects_a_payload_when_the_outbound_pool_is_full() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let transmission_profiles = transmission_profiles();

        PayloadAggregationProcedure::new().aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), OPTIMIZATION), 5, &mut elision).unwrap();

        for outbound in state.outbound_data_protocol_data_units.iter_mut() {
            outbound.in_use = true;
        }

        assert_eq!(PayloadCompletionProcedure::new().complete(&mut state, &transmission_profiles, 0, 5), Err(DelayTolerantPayloadConditioningProcedureError::OutboundDataProtocolDataUnitPoolFull));
        assert_eq!(state.payload_aggregators[0].payload_size(), 1);
    }
}
