use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ReceivedDataProtocolDataUnit;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit_header::DelayTolerantPayloadConditioningProtocolDataUnitHeader;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;

/// CCSDS 734.2-B-1 - E3.10 Data PDU Handling
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataProtocolDataUnitOutcome {
    Unacknowledged { collector_index: usize },
    Collected { collector_index: usize, deliver: bool },
    Duplicate { collector_index: usize },
}

impl DataProtocolDataUnitOutcome {
    /// CCSDS 734.2-B-1 - E3.10.2 Acknowledgment
    pub fn acknowledge(&self) -> bool {
        !matches!(self, Self::Unacknowledged { .. })
    }
}

/// CCSDS 734.2-B-1 - E3.10 Data PDU Handling
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataProtocolDataUnitReception {
    pub time_of_delivery: u64,
    pub remaining_time_to_live: u64,
    pub now: u64,
}

/// CCSDS 734.2-B-1 - E3.10 Data PDU Handling
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DataProtocolDataUnitHandlingProcedure;

impl DataProtocolDataUnitHandlingProcedure {
    /// CCSDS 734.2-B-1 - E3.10 Data PDU Handling
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - E3.10 Data PDU Handling
    pub fn handle(
        &self,
        state: &mut DelayTolerantPayloadConditioningState<'_>,
        source_endpoint_identifier: &EndpointIdentifier<'_>,
        header: &DelayTolerantPayloadConditioningProtocolDataUnitHeader,
        data_protocol_data_unit: &[u8],
        reception: &DataProtocolDataUnitReception,
    ) -> Result<DataProtocolDataUnitOutcome, DelayTolerantPayloadConditioningProcedureError> {
        let collector_index = match state.data_protocol_data_unit_collector_index(source_endpoint_identifier, header.profile_identifier) {
            Some(collector_index) => collector_index,
            None => match Self::instantiate(state, source_endpoint_identifier, header.profile_identifier) {
                Ok(collector_index) => collector_index,
                Err(error) => return Err(error),
            },
        };

        let payload_sequence_number = header.payload_sequence_number;

        if payload_sequence_number == 0 {
            return Ok(DataProtocolDataUnitOutcome::Unacknowledged { collector_index });
        }

        let payload_counter = state.data_protocol_data_unit_collectors[collector_index].payload_counter;
        let collected = |received: &&ReceivedDataProtocolDataUnit<'_>| received.in_use && received.collector_index == collector_index;

        if payload_sequence_number < payload_counter || state.received_data_protocol_data_units.iter().filter(collected).any(|received| received.payload_sequence_number == payload_sequence_number) {
            return Ok(DataProtocolDataUnitOutcome::Duplicate { collector_index });
        }

        let preceding_payload_sequence_number = match state
            .received_data_protocol_data_units
            .iter()
            .filter(collected)
            .map(|received| received.payload_sequence_number)
            .filter(|received_payload_sequence_number| *received_payload_sequence_number < payload_sequence_number)
            .max()
        {
            Some(preceding_payload_sequence_number) => preceding_payload_sequence_number,
            None => payload_counter - 1,
        };

        let expiration_time = reception.time_of_delivery.saturating_add(reception.remaining_time_to_live).saturating_sub(1).max(reception.now);
        let placeholder_expiration_time = if payload_sequence_number > preceding_payload_sequence_number + 1 { Some(expiration_time) } else { None };

        let received = match state.received_data_protocol_data_units.iter_mut().find(|received| !received.in_use) {
            Some(received) => received,
            None => return Err(DelayTolerantPayloadConditioningProcedureError::ReceivedDataProtocolDataUnitPoolFull),
        };

        if data_protocol_data_unit.len() > received.buffer.len() {
            return Err(DelayTolerantPayloadConditioningProcedureError::ReceivedDataProtocolDataUnitBufferTooSmall);
        }

        received.buffer[..data_protocol_data_unit.len()].copy_from_slice(data_protocol_data_unit);
        received.length = data_protocol_data_unit.len();
        received.collector_index = collector_index;
        received.payload_sequence_number = payload_sequence_number;
        received.placeholder_expiration_time = placeholder_expiration_time;
        received.in_use = true;

        let deliver = match state.first_received_data_protocol_data_unit_index(collector_index) {
            Some(first_index) => state.received_data_protocol_data_units[first_index].payload_sequence_number == payload_counter,
            None => false,
        };

        Ok(DataProtocolDataUnitOutcome::Collected { collector_index, deliver })
    }

    /// CCSDS 734.2-B-1 - E3.10.1 Data PDU Collector Instantiation
    fn instantiate(state: &mut DelayTolerantPayloadConditioningState<'_>, source_endpoint_identifier: &EndpointIdentifier<'_>, profile_identifier: u64) -> Result<usize, DelayTolerantPayloadConditioningProcedureError> {
        let collector_index = match state.data_protocol_data_unit_collectors.iter().position(|collector| !collector.in_use) {
            Some(collector_index) => collector_index,
            None => return Err(DelayTolerantPayloadConditioningProcedureError::DataProtocolDataUnitCollectorPoolFull),
        };

        let collector = &mut state.data_protocol_data_unit_collectors[collector_index];

        let source_endpoint_identifier_length = match source_endpoint_identifier.encode(collector.source_endpoint_identifier_buffer) {
            Ok(length) => length,
            Err(_) => return Err(DelayTolerantPayloadConditioningProcedureError::EndpointIdentifierBufferTooSmall),
        };

        collector.source_endpoint_identifier_length = source_endpoint_identifier_length;
        collector.profile_identifier = profile_identifier;
        collector.payload_counter = 1;
        collector.in_use = true;

        Ok(collector_index)
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
    use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_handling_procedure::data_protocol_data_unit_handling_procedure::DataProtocolDataUnitHandlingProcedure;
    use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_handling_procedure::data_protocol_data_unit_handling_procedure::DataProtocolDataUnitOutcome;
    use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_handling_procedure::data_protocol_data_unit_handling_procedure::DataProtocolDataUnitReception;
    use crate::function::delay_tolerant_payload_conditioning::test::TRANSPORT;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::ProtocolDataUnitType;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit_header::DelayTolerantPayloadConditioningProtocolDataUnitHeader;

    const RECEPTION: DataProtocolDataUnitReception = DataProtocolDataUnitReception {
        time_of_delivery: 20,
        remaining_time_to_live: 50,
        now: 20,
    };

    fn header(payload_sequence_number: u64) -> DelayTolerantPayloadConditioningProtocolDataUnitHeader {
        DelayTolerantPayloadConditioningProtocolDataUnitHeader::new(ProtocolDataUnitType::Data, TRANSPORT, payload_sequence_number)
    }

    #[test]
    fn delivers_an_unacknowledged_data_protocol_data_unit() {
        delay_tolerant_payload_conditioning_state!(state);

        let outcome = DataProtocolDataUnitHandlingProcedure::new().handle(&mut state, &endpoint_identifier(b"1.1"), &header(0), b"pdu", &RECEPTION).unwrap();

        assert_eq!(outcome, DataProtocolDataUnitOutcome::Unacknowledged { collector_index: 0 });
        assert!(!outcome.acknowledge());
        assert_eq!(state.data_protocol_data_unit_collectors[0].payload_counter, 1);
        assert!(state.received_data_protocol_data_units.iter().all(|received| !received.in_use));
    }

    #[test]
    fn collects_an_in_sequence_data_protocol_data_unit() {
        delay_tolerant_payload_conditioning_state!(state);

        let outcome = DataProtocolDataUnitHandlingProcedure::new().handle(&mut state, &endpoint_identifier(b"1.1"), &header(1), b"pdu", &RECEPTION).unwrap();

        assert_eq!(outcome, DataProtocolDataUnitOutcome::Collected { collector_index: 0, deliver: true });
        assert!(outcome.acknowledge());
        assert_eq!(&state.received_data_protocol_data_units[0].buffer[..3], b"pdu");
        assert_eq!(state.received_data_protocol_data_units[0].placeholder_expiration_time, None);
    }

    #[test]
    fn inserts_placeholders_for_a_gap() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = DataProtocolDataUnitHandlingProcedure::new();

        assert_eq!(procedure.handle(&mut state, &endpoint_identifier(b"1.1"), &header(4), b"pdu", &RECEPTION), Ok(DataProtocolDataUnitOutcome::Collected { collector_index: 0, deliver: false }));
        assert_eq!(state.received_data_protocol_data_units[0].placeholder_expiration_time, Some(69));

        let later = DataProtocolDataUnitReception {
            time_of_delivery: 30,
            remaining_time_to_live: 10,
            now: 30,
        };

        assert_eq!(procedure.handle(&mut state, &endpoint_identifier(b"1.1"), &header(2), b"pdu", &later), Ok(DataProtocolDataUnitOutcome::Collected { collector_index: 0, deliver: false }));
        assert_eq!(state.received_data_protocol_data_units[1].placeholder_expiration_time, Some(39));
        assert_eq!(state.received_data_protocol_data_units[0].placeholder_expiration_time, Some(69));
    }

    #[test]
    fn suppresses_duplicate_data_protocol_data_units() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = DataProtocolDataUnitHandlingProcedure::new();

        procedure.handle(&mut state, &endpoint_identifier(b"1.1"), &header(2), b"pdu", &RECEPTION).unwrap();

        assert_eq!(procedure.handle(&mut state, &endpoint_identifier(b"1.1"), &header(2), b"pdu", &RECEPTION), Ok(DataProtocolDataUnitOutcome::Duplicate { collector_index: 0 }));

        state.data_protocol_data_unit_collectors[0].payload_counter = 2;

        let outcome = procedure.handle(&mut state, &endpoint_identifier(b"1.1"), &header(1), b"pdu", &RECEPTION).unwrap();

        assert_eq!(outcome, DataProtocolDataUnitOutcome::Duplicate { collector_index: 0 });
        assert!(outcome.acknowledge());
        assert_eq!(state.received_data_protocol_data_units.iter().filter(|received| received.in_use).count(), 1);
    }

    #[test]
    fn rejects_data_protocol_data_units_beyond_its_pools() {
        delay_tolerant_payload_conditioning_state!(state);

        let procedure = DataProtocolDataUnitHandlingProcedure::new();

        assert_eq!(
            procedure.handle(&mut state, &endpoint_identifier(b"1.1"), &header(1), &[0u8; 129], &RECEPTION),
            Err(DelayTolerantPayloadConditioningProcedureError::ReceivedDataProtocolDataUnitBufferTooSmall)
        );

        for payload_sequence_number in 2..5 {
            procedure.handle(&mut state, &endpoint_identifier(b"1.1"), &header(payload_sequence_number), b"pdu", &RECEPTION).unwrap();
        }

        assert_eq!(procedure.handle(&mut state, &endpoint_identifier(b"1.1"), &header(5), b"pdu", &RECEPTION), Err(DelayTolerantPayloadConditioningProcedureError::ReceivedDataProtocolDataUnitPoolFull));

        procedure.handle(&mut state, &endpoint_identifier(b"2.1"), &header(0), b"pdu", &RECEPTION).unwrap();

        assert_eq!(procedure.handle(&mut state, &endpoint_identifier(b"3.1"), &header(0), b"pdu", &RECEPTION), Err(DelayTolerantPayloadConditioningProcedureError::DataProtocolDataUnitCollectorPoolFull));
    }
}
