use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::Delivery;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_slot;
use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;

/// RFC 5050 - 6.3 Reception of Custody Signals
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustodySignalOutcome {
    pub index: Option<usize>,
    pub custody_transfer_succeeded: bool,
    pub reason_code: CustodySignalReasonCode,
}

/// RFC 5050 - 6.3 Reception of Custody Signals
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReceptionOfCustodySignalsProcedure;

impl ReceptionOfCustodySignalsProcedure {
    /// RFC 5050 - 6.3 Reception of Custody Signals
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 6.3 Reception of Custody Signals
    pub fn receive<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize) -> Result<CustodySignalOutcome, ProcedureError> {
        let outcome = {
            let bundle = match decode_slot(state.stored_bundles, index) {
                Ok(bundle) => bundle,
                Err(error) => return Err(error),
            };

            let payload = match bundle.bundle_payload_block() {
                Some(bundle_payload_block) => bundle_payload_block.block_type_specific_data,
                None => return Err(ProcedureError::UnknownBundle),
            };

            let custody_signal = match AdministrativeRecord::decode(payload) {
                Ok(AdministrativeRecord::CustodySignal(custody_signal)) => custody_signal,
                Ok(_) => return Err(ProcedureError::UnknownBundle),
                Err(error) => return Err(ProcedureError::AdministrativeRecordError(error)),
            };

            let subject = (0..state.stored_bundles.len()).find(|subject_index| {
                let custody_accepted = match &state.stored_bundles[*subject_index].state {
                    Some(bundle_state) => bundle_state.retention_constraints.custody_accepted,
                    None => false,
                };

                match decode_slot(state.stored_bundles, *subject_index) {
                    Ok(subject) if custody_accepted => {
                        let payload_length = subject.bundle_payload_block().map(|bundle_payload_block| bundle_payload_block.block_type_specific_data.len() as u64);

                        let fragment_length = match subject.primary_bundle_block.fragment_offset {
                            Some(_) => payload_length,
                            None => None,
                        };

                        subject.primary_bundle_block.source_endpoint_identifier() == Ok(custody_signal.source_endpoint_identifier)
                            && subject.primary_bundle_block.creation_timestamp == custody_signal.creation_timestamp
                            && subject.primary_bundle_block.fragment_offset == custody_signal.fragment_offset
                            && fragment_length == custody_signal.fragment_length
                    },
                    _ => false,
                }
            });

            CustodySignalOutcome {
                index: subject,
                custody_transfer_succeeded: custody_signal.custody_transfer_succeeded,
                reason_code: custody_signal.reason_code,
            }
        };

        match state.bundle_state_mut(index) {
            Ok(bundle_state) => bundle_state.delivery = Delivery::Delivered,
            Err(error) => return Err(error),
        }

        state.discard_if_unconstrained(index);

        Ok(outcome)
    }
}

#[cfg(test)]
mod test {
    use crate::function::AdministrativeRecordRequest;
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::generate_administrative_record;
    use crate::function::reception_of_custody_signals_procedure::reception_of_custody_signals_procedure::CustodySignalOutcome;
    use crate::function::reception_of_custody_signals_procedure::reception_of_custody_signals_procedure::ReceptionOfCustodySignalsProcedure;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;
    use crate::function::test::stored_bundle_count;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;

    #[test]
    fn identifies_the_custodial_bundle() {
        agent_state!(state, 3);
        let mut bundle_state = BundleState::new(None, 0);

        bundle_state.retention_constraints.custody_accepted = true;

        let subject = TestBundle::new(SINGLETON, b"data").store(&mut state, bundle_state).unwrap();
        let administrative_record_request = AdministrativeRecordRequest::CustodySignal {
            custody_transfer_succeeded: false,
            reason_code: CustodySignalReasonCode::DepletedStorage,
        };

        let custody_signal = generate_administrative_record(&TestManagementInformationBase::new(1), &mut state, subject, administrative_record_request, time(5)).unwrap().unwrap();

        state.bundle_state_mut(custody_signal).unwrap().retention_constraints.dispatch_pending = false;

        assert_eq!(
            ReceptionOfCustodySignalsProcedure::new().receive(&mut state, custody_signal),
            Ok(CustodySignalOutcome {
                index: Some(subject),
                custody_transfer_succeeded: false,
                reason_code: CustodySignalReasonCode::DepletedStorage,
            })
        );
        assert_eq!(stored_bundle_count(&state), 1);
    }

    #[test]
    fn ignores_bundles_without_custody() {
        agent_state!(state, 3);
        let subject = TestBundle::new(SINGLETON, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();
        let administrative_record_request = AdministrativeRecordRequest::CustodySignal {
            custody_transfer_succeeded: true,
            reason_code: CustodySignalReasonCode::NoAdditionalInformation,
        };

        let custody_signal = generate_administrative_record(&TestManagementInformationBase::new(1), &mut state, subject, administrative_record_request, time(5)).unwrap().unwrap();

        assert_eq!(ReceptionOfCustodySignalsProcedure::new().receive(&mut state, custody_signal).unwrap().index, None);
    }

    #[test]
    fn rejects_a_bundle_that_is_not_a_custody_signal() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert!(matches!(ReceptionOfCustodySignalsProcedure::new().receive(&mut state, index), Err(ProcedureError::AdministrativeRecordError(_))));
    }
}
