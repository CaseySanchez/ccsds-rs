use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
use crate::function::delay_tolerant_payload_conditioning::TransmissionProfile;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;

/// CCSDS 734.2-B-1 - E3.5 Data PDU Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataProtocolDataUnitTransmission<'a, 'p> {
    pub destination_endpoint_identifier: EndpointIdentifier<'a>,
    pub transmission_profile: TransmissionProfile<'p>,
    pub lifetime: u64,
    pub data_protocol_data_unit: &'a [u8],
}

/// CCSDS 734.2-B-1 - E3.5 Data PDU Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DataProtocolDataUnitTransmissionProcedure;

impl DataProtocolDataUnitTransmissionProcedure {
    /// CCSDS 734.2-B-1 - E3.5 Data PDU Transmission
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - E3.5 Data PDU Transmission
    pub fn transmit<'a, 'p>(
        &self,
        state: &'a DelayTolerantPayloadConditioningState<'_>,
        transmission_profiles: &[TransmissionProfile<'p>],
        outbound_index: usize,
    ) -> Result<DataProtocolDataUnitTransmission<'a, 'p>, DelayTolerantPayloadConditioningProcedureError> {
        let outbound = &state.outbound_data_protocol_data_units[outbound_index];

        if !outbound.in_use {
            return Err(DelayTolerantPayloadConditioningProcedureError::UnknownOutboundDataProtocolDataUnit);
        }

        let payload_aggregator = &state.payload_aggregators[outbound.payload_aggregator_index];
        let transmission_profile = transmission_profiles[payload_aggregator.profile_index];

        let destination_endpoint_identifier = match payload_aggregator.destination_endpoint_identifier() {
            Some(destination_endpoint_identifier) => destination_endpoint_identifier,
            None => return Err(DelayTolerantPayloadConditioningProcedureError::UnknownOutboundDataProtocolDataUnit),
        };

        let elapsed_lifetime = transmission_profile.nominal_round_trip_time().saturating_mul(outbound.transmission_count);
        let lifetime = transmission_profile.lifetime.saturating_sub(elapsed_lifetime).max(1);

        Ok(DataProtocolDataUnitTransmission {
            destination_endpoint_identifier,
            transmission_profile,
            lifetime,
            data_protocol_data_unit: &outbound.buffer[..outbound.length],
        })
    }

    /// CCSDS 734.2-B-1 - E3.4 Payload Completion
    pub fn transmitted(
        &self,
        state: &mut DelayTolerantPayloadConditioningState<'_>,
        transmission_profiles: &[TransmissionProfile<'_>],
        outbound_index: usize,
        now: u64,
    ) -> Result<(), DelayTolerantPayloadConditioningProcedureError> {
        let outbound = &mut state.outbound_data_protocol_data_units[outbound_index];

        if !outbound.in_use {
            return Err(DelayTolerantPayloadConditioningProcedureError::UnknownOutboundDataProtocolDataUnit);
        }

        let transmission_profile = transmission_profiles[state.payload_aggregators[outbound.payload_aggregator_index].profile_index];

        outbound.transmission_count += 1;

        if transmission_profile.retransmission_limit == 0 {
            outbound.in_use = false;

            return Ok(());
        }

        outbound.acknowledgment_deadline = now.saturating_add(transmission_profile.nominal_round_trip_time());

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
    use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_transmission_procedure::data_protocol_data_unit_transmission_procedure::DataProtocolDataUnitTransmissionProcedure;
    use crate::function::delay_tolerant_payload_conditioning::payload_aggregation_procedure::payload_aggregation_procedure::PayloadAggregationProcedure;
    use crate::function::delay_tolerant_payload_conditioning::payload_completion_procedure::payload_completion_procedure::PayloadCompletionProcedure;
    use crate::function::delay_tolerant_payload_conditioning::test::TRANSPORT;
    use crate::function::delay_tolerant_payload_conditioning::test::TestElisionFunction;
    use crate::function::delay_tolerant_payload_conditioning::test::UNCONDITIONED;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier;
    use crate::function::delay_tolerant_payload_conditioning::test::transmission_profiles;
    use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;

    #[test]
    fn transmits_and_retains_a_transport_data_protocol_data_unit() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let transmission_profiles = transmission_profiles();
        let procedure = DataProtocolDataUnitTransmissionProcedure::new();

        PayloadAggregationProcedure::new().aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), TRANSPORT), 5, &mut elision).unwrap();
        PayloadCompletionProcedure::new().complete(&mut state, &transmission_profiles, 0, 5).unwrap();

        let transmission = procedure.transmit(&state, &transmission_profiles, 0).unwrap();

        assert_eq!(transmission.destination_endpoint_identifier, endpoint_identifier(b"2.1"));
        assert_eq!(transmission.transmission_profile.profile_identifier, TRANSPORT);
        assert_eq!(transmission.lifetime, 100);
        assert_eq!(transmission.data_protocol_data_unit, &[0b0000_0000, 1, 1, 7, 1, 1, b'a']);

        procedure.transmitted(&mut state, &transmission_profiles, 0, 5).unwrap();

        assert!(state.outbound_data_protocol_data_units[0].in_use);
        assert_eq!(state.outbound_data_protocol_data_units[0].acknowledgment_deadline, 30);
        assert_eq!(procedure.transmit(&state, &transmission_profiles, 0).unwrap().lifetime, 75);

        state.outbound_data_protocol_data_units[0].transmission_count = 4;

        assert_eq!(procedure.transmit(&state, &transmission_profiles, 0).unwrap().lifetime, 1);
    }

    #[test]
    fn discards_a_data_protocol_data_unit_without_transport_service() {
        delay_tolerant_payload_conditioning_state!(state);

        let mut elision = TestElisionFunction { invocations: 0 };
        let transmission_profiles = transmission_profiles();
        let procedure = DataProtocolDataUnitTransmissionProcedure::new();

        PayloadAggregationProcedure::new().aggregate(&mut state, &transmission_profiles, &SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), UNCONDITIONED), 5, &mut elision).unwrap();
        PayloadCompletionProcedure::new().complete(&mut state, &transmission_profiles, 0, 5).unwrap();
        procedure.transmitted(&mut state, &transmission_profiles, 0, 5).unwrap();

        assert!(!state.outbound_data_protocol_data_units[0].in_use);
        assert_eq!(procedure.transmit(&state, &transmission_profiles, 0), Err(DelayTolerantPayloadConditioningProcedureError::UnknownOutboundDataProtocolDataUnit));
        assert_eq!(procedure.transmitted(&mut state, &transmission_profiles, 0, 5), Err(DelayTolerantPayloadConditioningProcedureError::UnknownOutboundDataProtocolDataUnit));
    }
}
