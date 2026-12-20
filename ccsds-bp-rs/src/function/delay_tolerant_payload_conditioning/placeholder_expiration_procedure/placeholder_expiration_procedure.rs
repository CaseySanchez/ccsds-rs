use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;

/// CCSDS 734.2-B-1 - E3.12 Placeholder Expiration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlaceholderExpirationProcedure;

impl PlaceholderExpirationProcedure {
    /// CCSDS 734.2-B-1 - E3.12 Placeholder Expiration
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - E3.12 Placeholder Expiration
    pub fn expire(&self, state: &mut DelayTolerantPayloadConditioningState<'_>, now: u64) -> Option<usize> {
        for index in 0..state.received_data_protocol_data_units.len() {
            let received = &mut state.received_data_protocol_data_units[index];

            if !received.in_use || received.placeholder_expiration_time.is_none_or(|placeholder_expiration_time| now < placeholder_expiration_time) {
                continue;
            }

            received.placeholder_expiration_time = None;

            let collector_index = received.collector_index;
            let payload_counter = state.data_protocol_data_unit_collectors[collector_index].payload_counter;

            if let Some(first_index) = state.first_received_data_protocol_data_unit_index(collector_index) {
                let first = &state.received_data_protocol_data_units[first_index];
                let first_item_is_a_placeholder = first.placeholder_expiration_time.is_some() && first.payload_sequence_number > payload_counter;

                if !first_item_is_a_placeholder {
                    let payload_sequence_number = first.payload_sequence_number;

                    state.data_protocol_data_unit_collectors[collector_index].payload_counter = payload_sequence_number;

                    return Some(collector_index);
                }
            }
        }

        None
    }

    /// CCSDS 734.2-B-1 - E3.12 Placeholder Expiration
    pub fn next_expiration(&self, state: &DelayTolerantPayloadConditioningState<'_>) -> Option<u64> {
        state.received_data_protocol_data_units.iter().filter(|received| received.in_use).filter_map(|received| received.placeholder_expiration_time).min()
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::placeholder_expiration_procedure::placeholder_expiration_procedure::PlaceholderExpirationProcedure;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;

    #[test]
    fn advances_the_payload_counter_past_expired_placeholders() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = PlaceholderExpirationProcedure::new();

        state.data_protocol_data_unit_collectors[0].payload_counter = 1;
        state.data_protocol_data_unit_collectors[0].in_use = true;

        for (index, payload_sequence_number, placeholder_expiration_time) in [(0, 3, Some(40)), (1, 6, Some(30))] {
            state.received_data_protocol_data_units[index].payload_sequence_number = payload_sequence_number;
            state.received_data_protocol_data_units[index].placeholder_expiration_time = placeholder_expiration_time;
            state.received_data_protocol_data_units[index].in_use = true;
        }

        assert_eq!(procedure.expire(&mut state, 29), None);
        assert_eq!(procedure.expire(&mut state, 30), None);
        assert_eq!(state.received_data_protocol_data_units[1].placeholder_expiration_time, None);
        assert_eq!(state.data_protocol_data_unit_collectors[0].payload_counter, 1);
        assert_eq!(procedure.expire(&mut state, 40), Some(0));
        assert_eq!(state.data_protocol_data_unit_collectors[0].payload_counter, 3);
        assert_eq!(procedure.expire(&mut state, 40), None);
    }

    #[test]
    fn reports_the_earliest_placeholder_expiration_time() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = PlaceholderExpirationProcedure::new();

        state.received_data_protocol_data_units[0].placeholder_expiration_time = Some(10);
        state.received_data_protocol_data_units[1].placeholder_expiration_time = Some(40);
        state.received_data_protocol_data_units[1].in_use = true;
        state.received_data_protocol_data_units[2].in_use = true;

        assert_eq!(procedure.next_expiration(&state), Some(40));

        state.received_data_protocol_data_units[1].in_use = false;

        assert_eq!(procedure.next_expiration(&state), None);
    }
}
