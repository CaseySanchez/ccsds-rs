use crate::function::delay_tolerant_payload_conditioning::TransmissionProfile;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;

/// CCSDS 734.2-B-1 - E3.7 Retransmission Check
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetransmissionCheckProcedure;

impl RetransmissionCheckProcedure {
    /// CCSDS 734.2-B-1 - E3.7 Retransmission Check
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - E3.7 Retransmission Check
    pub fn check(&self, state: &mut DelayTolerantPayloadConditioningState<'_>, transmission_profiles: &[TransmissionProfile<'_>], now: u64, first_outbound_index: usize) -> Option<usize> {
        for index in first_outbound_index..state.outbound_data_protocol_data_units.len() {
            let outbound = &state.outbound_data_protocol_data_units[index];

            if !outbound.in_use || outbound.transmission_count == 0 || now < outbound.acknowledgment_deadline {
                continue;
            }

            let transmission_profile = transmission_profiles[state.payload_aggregators[outbound.payload_aggregator_index].profile_index];
            let retransmission_count = outbound.transmission_count - 1;

            if retransmission_count >= transmission_profile.retransmission_limit {
                state.outbound_data_protocol_data_units[index].in_use = false;

                continue;
            }

            return Some(index);
        }

        None
    }

    /// CCSDS 734.2-B-1 - E3.7 Retransmission Check
    pub fn next_expiration(&self, state: &DelayTolerantPayloadConditioningState<'_>) -> Option<u64> {
        state.outbound_data_protocol_data_units.iter().filter(|outbound| outbound.in_use && outbound.transmission_count != 0).map(|outbound| outbound.acknowledgment_deadline).min()
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::retransmission_check_procedure::retransmission_check_procedure::RetransmissionCheckProcedure;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::test::transmission_profiles;

    #[test]
    fn finds_data_protocol_data_units_eligible_for_retransmission() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = RetransmissionCheckProcedure::new();
        let transmission_profiles = transmission_profiles();

        state.payload_aggregators[0].profile_index = 0;
        state.outbound_data_protocol_data_units[1].transmission_count = 1;
        state.outbound_data_protocol_data_units[1].acknowledgment_deadline = 30;
        state.outbound_data_protocol_data_units[1].in_use = true;

        assert_eq!(procedure.check(&mut state, &transmission_profiles, 29, 0), None);
        assert_eq!(procedure.check(&mut state, &transmission_profiles, 30, 0), Some(1));
        assert_eq!(procedure.check(&mut state, &transmission_profiles, 30, 2), None);
    }

    #[test]
    fn discards_data_protocol_data_units_at_the_retransmission_limit() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = RetransmissionCheckProcedure::new();
        let transmission_profiles = transmission_profiles();

        state.outbound_data_protocol_data_units[0].transmission_count = 4;
        state.outbound_data_protocol_data_units[0].acknowledgment_deadline = 30;
        state.outbound_data_protocol_data_units[0].in_use = true;

        assert_eq!(procedure.check(&mut state, &transmission_profiles, 30, 0), None);
        assert!(!state.outbound_data_protocol_data_units[0].in_use);
    }

    #[test]
    fn reports_the_earliest_acknowledgment_deadline() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = RetransmissionCheckProcedure::new();

        state.outbound_data_protocol_data_units[0].acknowledgment_deadline = 10;
        state.outbound_data_protocol_data_units[0].in_use = true;
        state.outbound_data_protocol_data_units[1].transmission_count = 1;
        state.outbound_data_protocol_data_units[1].acknowledgment_deadline = 30;
        state.outbound_data_protocol_data_units[1].in_use = true;

        assert_eq!(procedure.next_expiration(&state), Some(30));

        state.outbound_data_protocol_data_units[1].in_use = false;

        assert_eq!(procedure.next_expiration(&state), None);
    }
}
