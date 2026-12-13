use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;

/// CCSDS 734.2-B-1 - E3.11 Payload Delivery
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PayloadDeliveryProcedure;

impl PayloadDeliveryProcedure {
    /// CCSDS 734.2-B-1 - E3.11 Payload Delivery
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - E3.11.1 General
    pub fn next(&self, state: &DelayTolerantPayloadConditioningState<'_>, collector_index: usize) -> Option<usize> {
        let payload_counter = state.data_protocol_data_unit_collectors[collector_index].payload_counter;

        match state.first_received_data_protocol_data_unit_index(collector_index) {
            Some(first_index) if state.received_data_protocol_data_units[first_index].payload_sequence_number == payload_counter => Some(first_index),
            _ => None,
        }
    }

    /// CCSDS 734.2-B-1 - E3.11.3 Data PDU Deletion
    pub fn delivered(&self, state: &mut DelayTolerantPayloadConditioningState<'_>, received_index: usize) {
        let received = &mut state.received_data_protocol_data_units[received_index];

        received.in_use = false;
        state.data_protocol_data_unit_collectors[received.collector_index].payload_counter += 1;
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::payload_delivery_procedure::payload_delivery_procedure::PayloadDeliveryProcedure;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;

    #[test]
    fn delivers_data_protocol_data_units_in_sequence() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = PayloadDeliveryProcedure::new();

        state.data_protocol_data_unit_collectors[0].payload_counter = 1;
        state.data_protocol_data_unit_collectors[0].in_use = true;

        for (index, payload_sequence_number) in [(0, 2), (1, 1), (2, 4)] {
            state.received_data_protocol_data_units[index].payload_sequence_number = payload_sequence_number;
            state.received_data_protocol_data_units[index].in_use = true;
        }

        assert_eq!(procedure.next(&state, 0), Some(1));

        procedure.delivered(&mut state, 1);

        assert_eq!(procedure.next(&state, 0), Some(0));

        procedure.delivered(&mut state, 0);

        assert_eq!(procedure.next(&state, 0), None);
        assert_eq!(state.data_protocol_data_unit_collectors[0].payload_counter, 3);
    }
}
