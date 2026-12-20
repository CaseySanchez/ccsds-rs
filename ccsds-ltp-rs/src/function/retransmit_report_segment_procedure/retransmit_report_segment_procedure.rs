use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::cancel_reception_session_with;
use crate::function::engine_state::QueuedSegment;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;

/// RFC 5326 - 6.8 Retransmit RS
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetransmitReportSegmentProcedure;

impl RetransmitReportSegmentProcedure {
    /// RFC 5326 - 6.8 Retransmit RS
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.8 Retransmit RS
    pub fn retransmit<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, reception_session_index: usize, report_serial_number: u64, outbox: &mut IndicationOutbox<'_>) -> Result<(), ProcedureError> {
        self.retransmit_affected(management_information_base, engine_state, reception_session_index, |report_segment_serial_number, _| report_segment_serial_number == report_serial_number, outbox)
    }

    /// RFC 5326 - 6.8 Retransmit RS
    pub fn retransmit_for_checkpoint<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, reception_session_index: usize, checkpoint_serial_number: u64, outbox: &mut IndicationOutbox<'_>) -> Result<(), ProcedureError> {
        self.retransmit_affected(management_information_base, engine_state, reception_session_index, |_, report_segment_checkpoint_serial_number| report_segment_checkpoint_serial_number == checkpoint_serial_number, outbox)
    }

    fn retransmit_affected<Mib: ManagementInformationBase>(
        &self,
        management_information_base: &Mib,
        engine_state: &mut EngineState<'_, Mib::Address>,
        reception_session_index: usize,
        affected: impl Fn(u64, u64) -> bool,
        outbox: &mut IndicationOutbox<'_>,
    ) -> Result<(), ProcedureError> {
        let state = match engine_state.reception_sessions[reception_session_index].state {
            Some(state) => state,
            None => return Err(ProcedureError::UnknownSession),
        };

        let remote_engine_identifier = state.session_identifier.session_originator;

        let underlying_communication_protocols_address = match management_information_base.remote_engine_configuration_information(remote_engine_identifier) {
            Some(remote_engine_configuration_information) => remote_engine_configuration_information.underlying_communication_protocols_address,
            None => return Ok(()),
        };

        let report_segment_retransmission_limit = management_information_base.local_engine_configuration_information().report_segment_retransmission_limit;
        let limit_exceeded = engine_state.reception_sessions[reception_session_index]
            .report_segments
            .iter()
            .flatten()
            .any(|report_segment| affected(report_segment.report_serial_number, report_segment.checkpoint_serial_number) && report_segment.transmission_count > report_segment_retransmission_limit);

        if limit_exceeded {
            return cancel_reception_session_with(management_information_base, engine_state, reception_session_index, ReasonCode::RetransmissionLimitExceeded, outbox);
        }

        for index in 0..engine_state.reception_sessions[reception_session_index].report_segments.len() {
            let report_serial_number = match engine_state.reception_sessions[reception_session_index].report_segments[index].as_mut() {
                Some(report_segment) if affected(report_segment.report_serial_number, report_segment.checkpoint_serial_number) => {
                    report_segment.transmission_count += 1;
                    report_segment.timer = None;

                    report_segment.report_serial_number
                },
                _ => continue,
            };

            if let Err(error) = engine_state.enqueue(
                Some(remote_engine_identifier),
                underlying_communication_protocols_address,
                QueuedSegment::ReportSegment {
                    session_identifier: state.session_identifier,
                    report_serial_number,
                },
            ) {
                return Err(ProcedureError::from(error));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::EngineIndication;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::reception_session::ReceptionSessionState;
    use crate::function::reception_session::ReportSegmentRecord;
    use crate::function::retransmit_report_segment_procedure::retransmit_report_segment_procedure::RetransmitReportSegmentProcedure;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::client_service_data;
    use crate::function::test::test_engine_state;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    const SESSION_IDENTIFIER: SessionIdentifier = SessionIdentifier {
        session_originator: REMOTE_ENGINE_IDENTIFIER,
        session_number: 1,
    };

    #[test]
    fn retransmits_report_segments_until_the_limit_is_exceeded() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = RetransmitReportSegmentProcedure::new();

        engine_state.reception_sessions[0].state = Some(ReceptionSessionState {
            session_identifier: SESSION_IDENTIFIER,
            client_service_identifier: 1,
            underlying_communication_protocols_address: None,
            red_part_length: None,
            block_length: None,
            highest_red_part_offset: Some(0),
            lowest_green_part_offset: None,
            last_primary_reception_report_upper_bound: Some(10),
            next_report_serial_number: 3,
            reception_reports_issued: 1,
            red_part_delivered: false,
            cancellation: None,
        });

        for (index, checkpoint_serial_number) in [5u64, 6].into_iter().enumerate() {
            engine_state.reception_sessions[0].report_segments[index] = Some(ReportSegmentRecord {
                report_serial_number: index as u64 + 1,
                checkpoint_serial_number,
                upper_bound: 10,
                lower_bound: 0,
                reception_claims_start: 0,
                reception_claims_end: 0,
                transmission_count: 1,
                timer: None,
                acknowledged: false,
            });
        }

        assert_eq!(procedure.retransmit_for_checkpoint(&management_information_base, &mut engine_state, 0, 6, &mut outbox), Ok(()));
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::ReportSegment {
                session_identifier: SESSION_IDENTIFIER,
                report_serial_number: 2,
            }
        );
        assert_eq!(procedure.retransmit(&management_information_base, &mut engine_state, 0, 2, &mut outbox), Ok(()));
        assert_eq!(engine_state.reception_sessions[0].report_segments[1].unwrap().transmission_count, 3);
        assert_eq!(engine_state.reception_sessions[0].report_segments[0].unwrap().transmission_count, 1);
        assert_eq!(procedure.retransmit(&management_information_base, &mut engine_state, 0, 2, &mut outbox), Ok(()));
        assert!(outbox.iter().eq([EngineIndication::ReceptionSessionCancellation {
            session_identifier: SESSION_IDENTIFIER,
            reason_code: ReasonCode::RetransmissionLimitExceeded,
            client_service_data: client_service_data(0),
        }]));
        assert!(engine_state.queue.iter().flatten().any(|queue_entry| matches!(
            queue_entry.queued_segment,
            QueuedSegment::CancelSegment {
                segment_type_code: SegmentTypeCode::CancelSegmentFromBlockReceiver,
                ..
            }
        )));
        assert!(!engine_state.queue.iter().flatten().any(|queue_entry| matches!(queue_entry.queued_segment, QueuedSegment::ReportSegment { .. })));
    }
}
