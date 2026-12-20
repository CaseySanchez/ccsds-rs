use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::SERIAL_NUMBER_MAXIMUM;
use crate::function::cancel_transmission_session_with;
use crate::function::engine_state::QueuedSegment;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::scope_list::Scope;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
use crate::protocol_data_unit::segment::report_segment::report_segment::ReportSegment;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// RFC 5326 - 6.13 Retransmit Data
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetransmitDataProcedure;

impl RetransmitDataProcedure {
    /// RFC 5326 - 6.13 Retransmit Data
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.13 Retransmit Data
    pub fn retransmit<Mib: ManagementInformationBase>(
        &self,
        management_information_base: &Mib,
        engine_state: &mut EngineState<'_, Mib::Address>,
        session_identifier: SessionIdentifier,
        report_segment: &ReportSegment<'_>,
        underlying_communication_protocols_address: Mib::Address,
        outbox: &mut IndicationOutbox<'_>,
    ) -> Result<Option<usize>, ProcedureError> {
        let local_engine_configuration_information = management_information_base.local_engine_configuration_information();

        let transmission_session_index = if session_identifier.session_originator == local_engine_configuration_information.local_engine_identifier {
            engine_state.transmission_session_index(session_identifier.session_number)
        } else {
            None
        };

        let state = transmission_session_index.and_then(|transmission_session_index| engine_state.transmission_sessions[transmission_session_index].state);

        let (remote_engine_identifier, address) = match state.and_then(|state| management_information_base.remote_engine_configuration_information(state.destination_ltp_engine_identifier)) {
            Some(remote_engine_configuration_information) => (Some(remote_engine_configuration_information.remote_engine_identifier), remote_engine_configuration_information.underlying_communication_protocols_address),
            None => (None, underlying_communication_protocols_address),
        };

        if let Err(error) = engine_state.enqueue(
            remote_engine_identifier,
            address,
            QueuedSegment::ReportAcknowledgmentSegment {
                session_identifier,
                report_serial_number: report_segment.report_serial_number,
            },
        ) {
            return Err(ProcedureError::from(error));
        }

        let (transmission_session_index, state) = match (transmission_session_index, state) {
            (Some(transmission_session_index), Some(state)) if state.cancellation.is_none() => (transmission_session_index, state),
            _ => return Ok(None),
        };

        let transmission_session = &mut engine_state.transmission_sessions[transmission_session_index];

        if transmission_session.report_serial_numbers.contains(&Some(report_segment.report_serial_number)) {
            return Ok(None);
        }

        let mut system_error = false;

        match transmission_session.report_serial_numbers.iter_mut().find(|report_serial_number| report_serial_number.is_none()) {
            Some(report_serial_number) => *report_serial_number = Some(report_segment.report_serial_number),
            None => system_error = true,
        }

        if report_segment.checkpoint_serial_number != 0
            && let Some(checkpoint_index) = transmission_session.checkpoint_index(report_segment.checkpoint_serial_number)
            && let Some(checkpoint) = transmission_session.checkpoints[checkpoint_index].as_mut()
        {
            checkpoint.timer = None;
        }

        for reception_claim in report_segment.reception_claims.iter() {
            let lower_bound = report_segment.lower_bound.saturating_add(reception_claim.offset);
            let upper_bound = lower_bound.saturating_add(reception_claim.length);

            if transmission_session.claimed_scopes.insert(Scope::new(lower_bound, upper_bound)).is_err() {
                system_error = true;
            }
        }

        if system_error {
            if let Err(error) = cancel_transmission_session_with(management_information_base, engine_state, transmission_session_index, ReasonCode::SystemErrorCondition, outbox) {
                return Err(error);
            }

            return Ok(None);
        }

        let scope = Scope::new(report_segment.lower_bound, report_segment.upper_bound.min(state.red_part_length));
        let missing_count = transmission_session.claimed_scopes.complement(scope).count();

        if missing_count == 0 {
            return Ok(Some(transmission_session_index));
        }

        let retransmission_cycles = state.retransmission_cycles + 1;

        if retransmission_cycles > local_engine_configuration_information.retransmission_cycle_limit {
            if let Err(error) = cancel_transmission_session_with(management_information_base, engine_state, transmission_session_index, ReasonCode::RetransmissionCyclesLimitExceeded, outbox) {
                return Err(error);
            }

            return Ok(None);
        }

        let checkpoint_serial_number = state.next_checkpoint_serial_number;

        if checkpoint_serial_number > SERIAL_NUMBER_MAXIMUM {
            if let Err(error) = cancel_transmission_session_with(management_information_base, engine_state, transmission_session_index, ReasonCode::SystemErrorCondition, outbox) {
                return Err(error);
            }

            return Ok(None);
        }

        if engine_state.queue.iter().filter(|queue_entry| queue_entry.is_none()).count() < missing_count {
            return Err(ProcedureError::QueueFull);
        }

        if let Some(state) = engine_state.transmission_sessions[transmission_session_index].state.as_mut() {
            state.retransmission_cycles = retransmission_cycles;
            state.next_checkpoint_serial_number = checkpoint_serial_number + 1;
        }

        for missing_index in 0..missing_count {
            let missing = match engine_state.transmission_sessions[transmission_session_index].claimed_scopes.complement(scope).nth(missing_index) {
                Some(missing) => missing,
                None => break,
            };

            let last = missing_index + 1 == missing_count;
            let queued_segment = QueuedSegment::DataSegment {
                session_number: session_identifier.session_number,
                scope: missing,
                final_segment_type_code: if last { SegmentTypeCode::RedDataCheckpoint } else { SegmentTypeCode::RedData },
                checkpoint_serial_number: if last { Some(checkpoint_serial_number) } else { None },
                report_serial_number: if last { Some(report_segment.report_serial_number) } else { None },
            };

            if let Err(error) = engine_state.enqueue(Some(state.destination_ltp_engine_identifier), address, queued_segment) {
                return Err(ProcedureError::from(error));
            }
        }

        Ok(Some(transmission_session_index))
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;
    use crate::function::EngineIndication;
    use crate::function::Timer;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::retransmit_data_procedure::retransmit_data_procedure::RetransmitDataProcedure;
    use crate::function::scope_list::Scope;
    use crate::function::test::INITIAL_SERIAL_NUMBER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::client_service_data;
    use crate::function::test::test_engine_state;
    use crate::function::test::transmission_session_state;
    use crate::function::transmission_session::Checkpoint;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim;
    use crate::protocol_data_unit::segment::report_segment::reception_claims::ReceptionClaims;
    use crate::protocol_data_unit::segment::report_segment::report_segment::ReportSegment;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    #[test]
    fn acknowledges_the_report_and_retransmits_missing_data() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = RetransmitDataProcedure::new();
        let state = transmission_session_state(40, 40);
        let reception_claims = [ReceptionClaim::new(0, 10), ReceptionClaim::new(20, 10)];
        let report_segment = ReportSegment::new(7, INITIAL_SERIAL_NUMBER, 40, 0, ReceptionClaims::Decoded(&reception_claims));

        engine_state.transmission_sessions[0].state = Some(state);
        engine_state.transmission_sessions[0].checkpoints[0] = Some(Checkpoint {
            checkpoint_serial_number: INITIAL_SERIAL_NUMBER,
            report_serial_number: 0,
            lower_bound: 30,
            upper_bound: 40,
            segment_type_code: SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock,
            transmission_count: 1,
            timer: Some(Timer {
                transmission_time: Duration::ZERO,
                expected_arrival_time: Duration::from_secs(4),
                suspended: false,
            }),
        });

        assert_eq!(procedure.retransmit(&management_information_base, &mut engine_state, state.session_identifier, &report_segment, 2, &mut outbox), Ok(Some(0)));
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::ReportAcknowledgmentSegment {
                session_identifier: state.session_identifier,
                report_serial_number: 7,
            }
        );
        assert_eq!(
            engine_state.queue[1].unwrap().queued_segment,
            QueuedSegment::DataSegment {
                session_number: 1,
                scope: Scope::new(10, 20),
                final_segment_type_code: SegmentTypeCode::RedData,
                checkpoint_serial_number: None,
                report_serial_number: None,
            }
        );
        assert_eq!(
            engine_state.queue[2].unwrap().queued_segment,
            QueuedSegment::DataSegment {
                session_number: 1,
                scope: Scope::new(30, 40),
                final_segment_type_code: SegmentTypeCode::RedDataCheckpoint,
                checkpoint_serial_number: Some(INITIAL_SERIAL_NUMBER + 1),
                report_serial_number: Some(7),
            }
        );
        assert!(engine_state.transmission_sessions[0].checkpoints[0].unwrap().timer.is_none());
        assert_eq!(engine_state.transmission_sessions[0].state.unwrap().retransmission_cycles, 1);

        assert_eq!(procedure.retransmit(&management_information_base, &mut engine_state, state.session_identifier, &report_segment, 2, &mut outbox), Ok(None));
        assert!(engine_state.queue[3].is_some());
        assert!(engine_state.queue[4].is_none());
    }

    #[test]
    fn acknowledges_reports_for_unknown_sessions() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let report_segment = ReportSegment::new(7, 0, 1, 0, ReceptionClaims::Decoded(&[]));
        let session_identifier = SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 9);

        assert_eq!(RetransmitDataProcedure::new().retransmit(&management_information_base, &mut engine_state, session_identifier, &report_segment, 5, &mut outbox), Ok(None));
        assert_eq!(engine_state.queue[0].unwrap().underlying_communication_protocols_address, 5);
        assert_eq!(engine_state.queue[0].unwrap().remote_engine_identifier, None);
    }

    #[test]
    fn cancels_when_the_retransmission_cycle_limit_is_exceeded() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut state = transmission_session_state(40, 40);
        let reception_claims = [ReceptionClaim::new(0, 10)];

        state.retransmission_cycles = 2;
        engine_state.transmission_sessions[0].state = Some(state);

        assert_eq!(
            RetransmitDataProcedure::new().retransmit(&management_information_base, &mut engine_state, state.session_identifier, &ReportSegment::new(7, 0, 40, 0, ReceptionClaims::Decoded(&reception_claims)), REMOTE_ENGINE_IDENTIFIER as u16, &mut outbox),
            Ok(None)
        );
        assert!(outbox.iter().eq([EngineIndication::TransmissionSessionCancellation {
            session_identifier: state.session_identifier,
            reason_code: ReasonCode::RetransmissionCyclesLimitExceeded,
            client_service_data: client_service_data(40),
        }]));
    }
}
