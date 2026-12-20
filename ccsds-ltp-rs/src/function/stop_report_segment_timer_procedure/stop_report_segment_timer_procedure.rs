use crate::function::engine_state::engine_state::EngineState;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// RFC 5326 - 6.14 Stop RS Timer
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StopReportSegmentTimerProcedure;

impl StopReportSegmentTimerProcedure {
    /// RFC 5326 - 6.14 Stop RS Timer
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.14 Stop RS Timer
    pub fn stop<Address: Copy>(&self, engine_state: &mut EngineState<'_, Address>, session_identifier: SessionIdentifier, report_serial_number: u64) -> Option<usize> {
        let reception_session_index = match engine_state.reception_session_index(session_identifier) {
            Some(reception_session_index) => reception_session_index,
            None => return None,
        };

        let reception_session = &mut engine_state.reception_sessions[reception_session_index];

        if let Some(report_segment_index) = reception_session.report_segment_index(report_serial_number)
            && let Some(report_segment) = reception_session.report_segments[report_segment_index].as_mut()
        {
            report_segment.timer = None;
            report_segment.acknowledged = true;
        }

        Some(reception_session_index)
    }
}

#[cfg(test)]
mod test {
    use crate::function::reception_session::ReceptionSessionState;
    use crate::function::reception_session::ReportSegmentRecord;
    use crate::function::stop_report_segment_timer_procedure::stop_report_segment_timer_procedure::StopReportSegmentTimerProcedure;
    use crate::function::test::test_engine_state;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    #[test]
    fn stops_the_report_segment_timer() {
        test_engine_state!(engine_state, outbox);

        let session_identifier = SessionIdentifier::new(2, 1);
        let procedure = StopReportSegmentTimerProcedure::new();

        engine_state.reception_sessions[1].state = Some(ReceptionSessionState {
            session_identifier,
            client_service_identifier: 1,
            underlying_communication_protocols_address: None,
            red_part_length: None,
            block_length: None,
            highest_red_part_offset: None,
            lowest_green_part_offset: None,
            last_primary_reception_report_upper_bound: None,
            next_report_serial_number: 2,
            reception_reports_issued: 1,
            red_part_delivered: false,
            cancellation: None,
        });
        engine_state.reception_sessions[1].report_segments[0] = Some(ReportSegmentRecord {
            report_serial_number: 1,
            checkpoint_serial_number: 1,
            upper_bound: 1,
            lower_bound: 0,
            reception_claims_start: 0,
            reception_claims_end: 0,
            transmission_count: 1,
            timer: None,
            acknowledged: false,
        });

        assert_eq!(procedure.stop(&mut engine_state, session_identifier, 1), Some(1));
        assert!(engine_state.reception_sessions[1].report_segments[0].unwrap().acknowledged);
        assert_eq!(procedure.stop(&mut engine_state, SessionIdentifier::new(2, 2), 1), None);
        assert_eq!(outbox.length, 0);
    }
}
