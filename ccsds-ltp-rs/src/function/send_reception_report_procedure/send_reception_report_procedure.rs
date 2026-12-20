use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::SERIAL_NUMBER_MAXIMUM;
use crate::function::cancel_reception_session_with;
use crate::function::engine_state::QueuedSegment;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::reception_session::ReportSegmentRecord;
use crate::function::scope_list::Scope;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
use crate::protocol_data_unit::segment::data_segment::data_segment::DataSegment;
use crate::protocol_data_unit::segment::extension::extensions::Extensions;
use crate::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim;
use crate::protocol_data_unit::segment::report_segment::reception_claims::ReceptionClaims;
use crate::protocol_data_unit::segment::report_segment::report_segment::ReportSegment;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::segment_header::SegmentHeader;

/// RFC 5326 - 6.11 Send Reception Report
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SendReceptionReportProcedure;

impl SendReceptionReportProcedure {
    /// RFC 5326 - 6.11 Send Reception Report
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.11 Send Reception Report
    pub fn send<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, reception_session_index: usize, checkpoint: &DataSegment<'_>, outbox: &mut IndicationOutbox<'_>) -> Result<(), ProcedureError> {
        let (checkpoint_serial_number, report_serial_number) = match (checkpoint.checkpoint_serial_number, checkpoint.report_serial_number) {
            (Some(checkpoint_serial_number), Some(report_serial_number)) => (checkpoint_serial_number, report_serial_number),
            _ => return Ok(()),
        };

        let state = match engine_state.reception_sessions[reception_session_index].state {
            Some(state) => state,
            None => return Err(ProcedureError::UnknownSession),
        };

        let remote_engine_identifier = state.session_identifier.session_originator;

        let remote_engine_configuration_information = match management_information_base.remote_engine_configuration_information(remote_engine_identifier) {
            Some(remote_engine_configuration_information) => remote_engine_configuration_information,
            None => return Ok(()),
        };

        if state.reception_reports_issued >= management_information_base.local_engine_configuration_information().reception_problem_limit {
            return cancel_reception_session_with(management_information_base, engine_state, reception_session_index, ReasonCode::RetransmissionLimitExceeded, outbox);
        }

        let upper_bound = checkpoint.offset.saturating_add(checkpoint.length());
        let primary = report_serial_number == 0;
        let reception_session = &mut engine_state.reception_sessions[reception_session_index];

        let lower_bound = if primary {
            state.last_primary_reception_report_upper_bound.unwrap_or(0)
        } else {
            match reception_session.report_segment_index(report_serial_number).and_then(|report_segment_index| reception_session.report_segments[report_segment_index]) {
                Some(report_segment) => report_segment.lower_bound,
                None => 0,
            }
        };

        if lower_bound >= upper_bound {
            return Ok(());
        }

        let segment_header_length = SegmentHeader::new(SegmentTypeCode::ReportSegment, state.session_identifier, Extensions::Decoded(&[])).encoded_length();
        let maximum_report_segment_length = remote_engine_configuration_information.maximum_segment_length.saturating_sub(segment_header_length);
        let first_report_serial_number = state.next_report_serial_number;
        let mut next_report_serial_number = first_report_serial_number;
        let mut system_error = false;
        let reception_claims_start = reception_session.reception_claims_length;
        let mut reception_claims_total_end = reception_claims_start;

        for claim in reception_session.received_scopes.intersection(Scope::new(lower_bound, upper_bound)) {
            match reception_session.reception_claims.get_mut(reception_claims_total_end) {
                Some(reception_claim) => *reception_claim = ReceptionClaim::new(claim.lower_bound, claim.upper_bound - claim.lower_bound),
                None => {
                    system_error = true;

                    break;
                },
            }

            reception_claims_total_end += 1;
        }

        let mut report_segment_lower_bound = lower_bound;
        let mut reception_claims_end = reception_claims_start;

        while !system_error {
            if next_report_serial_number > SERIAL_NUMBER_MAXIMUM {
                system_error = true;

                break;
            }

            let report_segment_reception_claims_start = reception_claims_end;

            while reception_claims_end < reception_claims_total_end {
                reception_session.reception_claims[reception_claims_end].offset -= report_segment_lower_bound;

                let candidate_reception_claims_end = reception_claims_end + 1;

                let candidate = ReportSegment::new(
                    next_report_serial_number,
                    checkpoint_serial_number,
                    upper_bound,
                    report_segment_lower_bound,
                    ReceptionClaims::Decoded(&reception_session.reception_claims[report_segment_reception_claims_start..candidate_reception_claims_end]),
                );

                if candidate.encoded_length() > maximum_report_segment_length {
                    reception_session.reception_claims[reception_claims_end].offset += report_segment_lower_bound;

                    if reception_claims_end == report_segment_reception_claims_start {
                        return Err(ProcedureError::MaximumSegmentLengthTooSmall);
                    }

                    break;
                }

                reception_claims_end += 1;
            }

            let report_segment_upper_bound = if reception_claims_end == reception_claims_total_end {
                upper_bound
            } else {
                let last_reception_claim = reception_session.reception_claims[reception_claims_end - 1];

                report_segment_lower_bound + last_reception_claim.offset + last_reception_claim.length
            };

            match reception_session.report_segments.iter_mut().find(|report_segment| report_segment.is_none()) {
                Some(report_segment) => {
                    *report_segment = Some(ReportSegmentRecord {
                        report_serial_number: next_report_serial_number,
                        checkpoint_serial_number,
                        upper_bound: report_segment_upper_bound,
                        lower_bound: report_segment_lower_bound,
                        reception_claims_start: report_segment_reception_claims_start,
                        reception_claims_end,
                        transmission_count: 1,
                        timer: None,
                        acknowledged: false,
                    });
                },
                None => {
                    system_error = true;

                    break;
                },
            }

            next_report_serial_number += 1;
            report_segment_lower_bound = report_segment_upper_bound;

            if report_segment_upper_bound == upper_bound {
                break;
            }
        }

        reception_session.reception_claims_length = reception_claims_end;

        if system_error {
            return cancel_reception_session_with(management_information_base, engine_state, reception_session_index, ReasonCode::SystemErrorCondition, outbox);
        }

        for report_serial_number in first_report_serial_number..next_report_serial_number {
            if let Err(error) = engine_state.enqueue(
                Some(remote_engine_identifier),
                remote_engine_configuration_information.underlying_communication_protocols_address,
                QueuedSegment::ReportSegment {
                    session_identifier: state.session_identifier,
                    report_serial_number,
                },
            ) {
                return Err(ProcedureError::from(error));
            }
        }

        if let Some(state) = engine_state.reception_sessions[reception_session_index].state.as_mut() {
            state.next_report_serial_number = next_report_serial_number;
            state.reception_reports_issued += 1;

            if primary {
                state.last_primary_reception_report_upper_bound = Some(upper_bound);
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::EngineIndication;
    use crate::function::ProcedureError;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::reception_session::ReceptionSessionState;
    use crate::function::scope_list::Scope;
    use crate::function::send_reception_report_procedure::send_reception_report_procedure::SendReceptionReportProcedure;
    use crate::function::test::INITIAL_SERIAL_NUMBER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::client_service_data;
    use crate::function::test::test_engine_state;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::data_segment::data_segment::DataSegment;
    use crate::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    const SESSION_IDENTIFIER: SessionIdentifier = SessionIdentifier {
        session_originator: REMOTE_ENGINE_IDENTIFIER,
        session_number: 1,
    };

    fn reception_session_state() -> ReceptionSessionState<u16> {
        ReceptionSessionState {
            session_identifier: SESSION_IDENTIFIER,
            client_service_identifier: 1,
            underlying_communication_protocols_address: None,
            red_part_length: Some(40),
            block_length: Some(40),
            highest_red_part_offset: Some(30),
            lowest_green_part_offset: None,
            last_primary_reception_report_upper_bound: None,
            next_report_serial_number: INITIAL_SERIAL_NUMBER,
            reception_reports_issued: 0,
            red_part_delivered: false,
            cancellation: None,
        }
    }

    #[test]
    fn sends_a_primary_reception_report() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);

        engine_state.reception_sessions[0].state = Some(reception_session_state());
        engine_state.reception_sessions[0].received_scopes.insert(Scope::new(0, 10)).unwrap();
        engine_state.reception_sessions[0].received_scopes.insert(Scope::new(20, 40)).unwrap();

        assert_eq!(SendReceptionReportProcedure::new().send(&management_information_base, &mut engine_state, 0, &DataSegment::new(1, 30, Some(7), Some(0), &[0; 10]), &mut outbox), Ok(()));

        let reception_session = &engine_state.reception_sessions[0];
        let report_segment = reception_session.report_segments[0].unwrap();

        assert_eq!(report_segment.report_serial_number, INITIAL_SERIAL_NUMBER);
        assert_eq!(report_segment.checkpoint_serial_number, 7);
        assert_eq!((report_segment.lower_bound, report_segment.upper_bound), (0, 40));
        assert_eq!(reception_session.reception_claims_of(&report_segment), &[ReceptionClaim::new(0, 10), ReceptionClaim::new(20, 20)]);
        assert_eq!(reception_session.state.unwrap().last_primary_reception_report_upper_bound, Some(40));
        assert_eq!(reception_session.state.unwrap().next_report_serial_number, INITIAL_SERIAL_NUMBER + 1);
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::ReportSegment {
                session_identifier: SESSION_IDENTIFIER,
                report_serial_number: INITIAL_SERIAL_NUMBER,
            }
        );
    }

    #[test]
    fn sends_a_secondary_reception_report_split_across_report_segments() {
        test_engine_state!(engine_state, outbox);

        let mut management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = SendReceptionReportProcedure::new();

        management_information_base.maximum_segment_length = 14;
        engine_state.reception_sessions[0].state = Some(reception_session_state());
        engine_state.reception_sessions[0].received_scopes.insert(Scope::new(0, 10)).unwrap();
        engine_state.reception_sessions[0].received_scopes.insert(Scope::new(20, 25)).unwrap();
        engine_state.reception_sessions[0].received_scopes.insert(Scope::new(30, 40)).unwrap();

        procedure.send(&management_information_base, &mut engine_state, 0, &DataSegment::new(1, 30, Some(7), Some(0), &[0; 10]), &mut outbox).unwrap();

        let first_reception_report = engine_state.reception_sessions[0].report_segments.iter().flatten().count();

        assert!(first_reception_report > 1);

        let report_segments = &engine_state.reception_sessions[0].report_segments;

        assert_eq!(report_segments[0].unwrap().lower_bound, 0);
        assert_eq!(report_segments[first_reception_report - 1].unwrap().upper_bound, 40);

        for index in 1..first_reception_report {
            assert_eq!(report_segments[index].unwrap().lower_bound, report_segments[index - 1].unwrap().upper_bound);
        }

        procedure.send(&management_information_base, &mut engine_state, 0, &DataSegment::new(1, 20, Some(8), Some(INITIAL_SERIAL_NUMBER), &[0; 5]), &mut outbox).unwrap();

        let secondary = engine_state.reception_sessions[0].report_segments[first_reception_report].unwrap();

        assert_eq!((secondary.lower_bound, secondary.checkpoint_serial_number), (0, 8));
    }

    #[test]
    fn does_not_send_a_report_with_an_empty_scope() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut state = reception_session_state();

        state.last_primary_reception_report_upper_bound = Some(40);
        engine_state.reception_sessions[0].state = Some(state);

        assert_eq!(SendReceptionReportProcedure::new().send(&management_information_base, &mut engine_state, 0, &DataSegment::new(1, 30, Some(7), Some(0), &[0; 10]), &mut outbox), Ok(()));
        assert!(engine_state.queue.iter().all(|queue_entry| queue_entry.is_none()));
    }

    #[test]
    fn cancels_when_the_reception_problem_limit_is_exceeded() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut state = reception_session_state();

        state.reception_reports_issued = 4;
        engine_state.reception_sessions[0].state = Some(state);

        assert_eq!(SendReceptionReportProcedure::new().send(&management_information_base, &mut engine_state, 0, &DataSegment::new(1, 30, Some(7), Some(0), &[0; 10]), &mut outbox), Ok(()));
        assert!(outbox.iter().eq([EngineIndication::ReceptionSessionCancellation {
            session_identifier: SESSION_IDENTIFIER,
            reason_code: ReasonCode::RetransmissionLimitExceeded,
            client_service_data: client_service_data(0),
        }]));
    }

    #[test]
    fn cancels_when_the_report_serial_number_exceeds_the_maximum() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut state = reception_session_state();

        state.next_report_serial_number = (1 << 32) + 1;
        engine_state.reception_sessions[0].state = Some(state);
        engine_state.reception_sessions[0].received_scopes.insert(Scope::new(30, 40)).unwrap();

        assert_eq!(SendReceptionReportProcedure::new().send(&management_information_base, &mut engine_state, 0, &DataSegment::new(1, 30, Some(7), Some(0), &[0; 10]), &mut outbox), Ok(()));
        assert!(outbox.iter().eq([EngineIndication::ReceptionSessionCancellation {
            session_identifier: SESSION_IDENTIFIER,
            reason_code: ReasonCode::SystemErrorCondition,
            client_service_data: client_service_data(0),
        }]));
    }

    #[test]
    fn rejects_a_maximum_segment_length_too_small_for_a_reception_claim() {
        test_engine_state!(engine_state, outbox);

        let mut management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);

        management_information_base.maximum_segment_length = 4;
        engine_state.reception_sessions[0].state = Some(reception_session_state());
        engine_state.reception_sessions[0].received_scopes.insert(Scope::new(30, 40)).unwrap();

        assert_eq!(
            SendReceptionReportProcedure::new().send(&management_information_base, &mut engine_state, 0, &DataSegment::new(1, 30, Some(7), Some(0), &[0; 10]), &mut outbox),
            Err(ProcedureError::MaximumSegmentLengthTooSmall)
        );
    }
}
