use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::emit_aggregate_custody_signal;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;

/// CCSDS 734.2-B-1 - D4.2.2 Requirements
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AggregateCustodySignalGenerationProcedure;

impl AggregateCustodySignalGenerationProcedure {
    /// CCSDS 734.2-B-1 - D4.2.2 Requirements
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - D4.2.2 Requirements
    pub fn generate<Mib: ManagementInformationBase, Neighbor: Copy>(&self, management_information_base: &Mib, state: &mut BundleProtocolAgentState<'_, Neighbor>, now: DelayTolerantNetworkingTime) -> Result<Option<usize>, ProcedureError> {
        let pending_index = match state.pending_aggregate_custody_signals.iter().position(|pending| match pending.status {
            Some(status) => status.aggregate_custody_signal_generation_deadline <= now.seconds,
            None => false,
        }) {
            Some(pending_index) => pending_index,
            None => return Ok(None),
        };

        if state.pending_aggregate_custody_signals[pending_index].custody_identifier_count == 0 {
            state.pending_aggregate_custody_signals[pending_index].close();

            return Ok(None);
        }

        let index = match emit_aggregate_custody_signal(management_information_base, state, pending_index, now) {
            Ok(index) => index,
            Err(error) => return Err(error),
        };

        state.pending_aggregate_custody_signals[pending_index].close();

        Ok(Some(index))
    }
}

#[cfg(test)]
mod test {
    use crate::function::aggregate_custody_signal_generation_procedure::aggregate_custody_signal_generation_procedure::AggregateCustodySignalGenerationProcedure;
    use crate::function::decode_stored_bundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;
    use crate::function::test::endpoint_identifier;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
    use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;

    #[test]
    fn emits_a_pending_aggregate_custody_signal_after_its_deadline() {
        agent_state!(state, 1);
        let management_information_base = TestManagementInformationBase::new(2);

        state.pending_aggregate_custody_signals[0].open(&endpoint_identifier(b"ipn:1.0"), true, CustodySignalReasonCode::NoAdditionalInformation).unwrap();
        state.pending_aggregate_custody_signals[0].insert(4);
        state.pending_aggregate_custody_signals[0].insert(5);
        state.pending_aggregate_custody_signals[0].status.as_mut().unwrap().aggregate_custody_signal_generation_deadline = 60;

        assert_eq!(AggregateCustodySignalGenerationProcedure::new().generate(&management_information_base, &mut state, time(59)), Ok(None));

        let index = AggregateCustodySignalGenerationProcedure::new().generate(&management_information_base, &mut state, time(60)).unwrap().unwrap();
        let bundle = decode_stored_bundle(&state, index).unwrap();

        assert_eq!(bundle.primary_bundle_block.destination_endpoint_identifier(), Ok(endpoint_identifier(b"ipn:1.0")));
        assert_eq!(bundle.primary_bundle_block.source_endpoint_identifier(), Ok(endpoint_identifier(b"ipn:2.0")));
        assert_eq!(bundle.primary_bundle_block.lifetime, 1000);

        match AdministrativeRecord::decode(bundle.bundle_payload_block().unwrap().block_type_specific_data).unwrap() {
            AdministrativeRecord::AggregateCustodySignal(aggregate_custody_signal) => {
                assert!(aggregate_custody_signal.custody_transfer_succeeded);
                assert_eq!(aggregate_custody_signal.fills.iter().count(), 1);
            },
            _ => panic!(),
        }

        assert!(state.pending_aggregate_custody_signals[0].status.is_none());
        assert!(state.bundle_state(index).unwrap().retention_constraints.dispatch_pending);
    }

    #[test]
    fn emits_nothing_without_pending_aggregate_custody_signals() {
        agent_state!(state, 1);

        assert_eq!(AggregateCustodySignalGenerationProcedure::new().generate(&TestManagementInformationBase::new(2), &mut state, time(60)), Ok(None));
    }
}
