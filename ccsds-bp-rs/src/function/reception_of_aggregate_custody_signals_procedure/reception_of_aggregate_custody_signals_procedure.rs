use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::Delivery;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_slot;
use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;
use crate::protocol_data_unit::administrative_record::aggregate_custody_signal::AggregateCustodySignal;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::bundle::bundle::Bundle;

/// CCSDS 734.2-B-1 - D4.2.2 Requirements
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AggregateCustodySignalOutcome {
    pub custody_transfer_succeeded: bool,
    pub reason_code: CustodySignalReasonCode,
    pub time_of_signal: DelayTolerantNetworkingTime,
}

/// CCSDS 734.2-B-1 - D4.2.2 Requirements
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReceptionOfAggregateCustodySignalsProcedure;

impl ReceptionOfAggregateCustodySignalsProcedure {
    /// CCSDS 734.2-B-1 - D4.2.2 Requirements
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - D4.2.2 Requirements
    pub fn receive<Neighbor: Copy>(&self, state: &BundleProtocolAgentState<'_, Neighbor>, index: usize) -> Result<AggregateCustodySignalOutcome, ProcedureError> {
        let bundle = match decode_slot(state.stored_bundles, index) {
            Ok(bundle) => bundle,
            Err(error) => return Err(error),
        };

        let aggregate_custody_signal = match decode_aggregate_custody_signal(&bundle) {
            Ok(aggregate_custody_signal) => aggregate_custody_signal,
            Err(error) => return Err(error),
        };

        let time_of_signal = match DelayTolerantNetworkingTime::new(bundle.primary_bundle_block.creation_timestamp.time, 0) {
            Ok(time_of_signal) => time_of_signal,
            Err(error) => return Err(ProcedureError::AdministrativeRecordError(error)),
        };

        Ok(AggregateCustodySignalOutcome {
            custody_transfer_succeeded: aggregate_custody_signal.custody_transfer_succeeded,
            reason_code: aggregate_custody_signal.reason_code,
            time_of_signal,
        })
    }

    /// CCSDS 734.2-B-1 - D4.2.2 Requirements
    pub fn subject<Neighbor: Copy>(&self, state: &BundleProtocolAgentState<'_, Neighbor>, index: usize, start: usize) -> Result<Option<usize>, ProcedureError> {
        let bundle = match decode_slot(state.stored_bundles, index) {
            Ok(bundle) => bundle,
            Err(error) => return Err(error),
        };

        let aggregate_custody_signal = match decode_aggregate_custody_signal(&bundle) {
            Ok(aggregate_custody_signal) => aggregate_custody_signal,
            Err(error) => return Err(error),
        };

        Ok((start..state.stored_bundles.len()).find(|subject_index| match &state.stored_bundles[*subject_index].state {
            Some(bundle_state) => match bundle_state.custody_identifier {
                Some(custody_identifier) => bundle_state.retention_constraints.custody_accepted && aggregate_custody_signal.fills.iter().any(|fill| fill.contains(custody_identifier)),
                None => false,
            },
            None => false,
        }))
    }

    /// CCSDS 734.2-B-1 - D4.2.2 Requirements
    pub fn received<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize) -> Result<(), ProcedureError> {
        match state.bundle_state_mut(index) {
            Ok(bundle_state) => bundle_state.delivery = Delivery::Delivered,
            Err(error) => return Err(error),
        }

        state.discard_if_unconstrained(index);

        Ok(())
    }
}

fn decode_aggregate_custody_signal<'a>(bundle: &Bundle<'a>) -> Result<AggregateCustodySignal<'a>, ProcedureError> {
    let payload = match bundle.bundle_payload_block() {
        Some(bundle_payload_block) => bundle_payload_block.block_type_specific_data,
        None => return Err(ProcedureError::UnknownAggregateCustodySignal),
    };

    match AdministrativeRecord::decode(payload) {
        Ok(AdministrativeRecord::AggregateCustodySignal(aggregate_custody_signal)) => Ok(aggregate_custody_signal),
        Ok(_) => Err(ProcedureError::UnknownAggregateCustodySignal),
        Err(error) => Err(ProcedureError::AdministrativeRecordError(error)),
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::emit_aggregate_custody_signal;
    use crate::function::reception_of_aggregate_custody_signals_procedure::reception_of_aggregate_custody_signals_procedure::AggregateCustodySignalOutcome;
    use crate::function::reception_of_aggregate_custody_signals_procedure::reception_of_aggregate_custody_signals_procedure::ReceptionOfAggregateCustodySignalsProcedure;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;
    use crate::function::test::endpoint_identifier;
    use crate::function::test::stored_bundle_count;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;

    fn custodial(custody_identifier: u64) -> BundleState<u8> {
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.retention_constraints.custody_accepted = true;
        bundle_state.custody_identifier = Some(custody_identifier);

        bundle_state
    }

    #[test]
    fn identifies_each_bundle_by_custody_identifier() {
        agent_state!(state, 4);
        let first = TestBundle::new(SINGLETON, b"one").store(&mut state, custodial(3)).unwrap();

        TestBundle::new(SINGLETON, b"two").store(&mut state, custodial(9)).unwrap();

        let third = TestBundle::new(SINGLETON, b"six").store(&mut state, custodial(4)).unwrap();

        state.pending_aggregate_custody_signals[0].open(&endpoint_identifier(b"ipn:1.0"), false, CustodySignalReasonCode::DepletedStorage).unwrap();
        state.pending_aggregate_custody_signals[0].insert(3);
        state.pending_aggregate_custody_signals[0].insert(4);

        let signal = emit_aggregate_custody_signal(&TestManagementInformationBase::new(1), &mut state, 0, time(70)).unwrap();
        let procedure = ReceptionOfAggregateCustodySignalsProcedure::new();

        assert_eq!(
            procedure.receive(&state, signal),
            Ok(AggregateCustodySignalOutcome {
                custody_transfer_succeeded: false,
                reason_code: CustodySignalReasonCode::DepletedStorage,
                time_of_signal: time(70),
            })
        );
        assert_eq!(procedure.subject(&state, signal, 0), Ok(Some(first)));
        assert_eq!(procedure.subject(&state, signal, first + 1), Ok(Some(third)));
        assert_eq!(procedure.subject(&state, signal, third + 1), Ok(None));

        state.bundle_state_mut(signal).unwrap().retention_constraints.dispatch_pending = false;
        procedure.received(&mut state, signal).unwrap();

        assert_eq!(stored_bundle_count(&state), 3);
    }

    #[test]
    fn rejects_a_bundle_that_is_not_an_aggregate_custody_signal() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert!(matches!(ReceptionOfAggregateCustodySignalsProcedure::new().receive(&state, index), Err(ProcedureError::AdministrativeRecordError(_))));
    }
}
