use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;

/// CCSDS 734.2-B-1 - E3.6 Payload Time Limit Check
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PayloadTimeLimitCheckProcedure;

impl PayloadTimeLimitCheckProcedure {
    /// CCSDS 734.2-B-1 - E3.6 Payload Time Limit Check
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - E3.6 Payload Time Limit Check
    pub fn check(&self, state: &DelayTolerantPayloadConditioningState<'_>, now: u64, first_payload_aggregator_index: usize) -> Option<usize> {
        state
            .payload_aggregators
            .iter()
            .enumerate()
            .skip(first_payload_aggregator_index)
            .find(|(_, payload_aggregator)| payload_aggregator.in_use && now >= payload_aggregator.aggregation_deadline)
            .map(|(index, _)| index)
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::payload_time_limit_check_procedure::payload_time_limit_check_procedure::PayloadTimeLimitCheckProcedure;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;

    #[test]
    fn finds_payloads_past_their_aggregation_deadline() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = PayloadTimeLimitCheckProcedure::new();

        state.payload_aggregators[0].aggregation_deadline = 10;
        state.payload_aggregators[0].in_use = true;
        state.payload_aggregators[1].aggregation_deadline = 20;
        state.payload_aggregators[1].in_use = true;

        assert_eq!(procedure.check(&state, 9, 0), None);
        assert_eq!(procedure.check(&state, 10, 0), Some(0));
        assert_eq!(procedure.check(&state, 10, 1), None);
        assert_eq!(procedure.check(&state, 20, 1), Some(1));
    }
}
