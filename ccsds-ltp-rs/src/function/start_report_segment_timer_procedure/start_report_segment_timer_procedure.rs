use core::time::Duration;

use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::start_timer;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// RFC 5326 - 6.3 Start RS Timer
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StartReportSegmentTimerProcedure;

impl StartReportSegmentTimerProcedure {
    /// RFC 5326 - 6.3 Start RS Timer
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.3 Start RS Timer
    pub fn start<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, session_identifier: SessionIdentifier, report_serial_number: u64, now: Duration) {
        let reception_session_index = match engine_state.reception_session_index(session_identifier) {
            Some(reception_session_index) => reception_session_index,
            None => return,
        };

        let timer = start_timer(management_information_base, engine_state, session_identifier.session_originator, now);
        let reception_session = &mut engine_state.reception_sessions[reception_session_index];

        if let Some(report_segment_index) = reception_session.report_segment_index(report_serial_number)
            && let Some(report_segment) = reception_session.report_segments[report_segment_index].as_mut()
        {
            report_segment.timer = timer;
        }
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::reception_session::ReceptionSessionState;
    use crate::function::reception_session::ReportSegmentRecord;
    use crate::function::start_report_segment_timer_procedure::start_report_segment_timer_procedure::StartReportSegmentTimerProcedure;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::ROUND_TRIP;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::test_engine_state;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    #[test]
    fn starts_the_report_segment_timer() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let session_identifier = SessionIdentifier::new(REMOTE_ENGINE_IDENTIFIER, 1);

        engine_state.reception_sessions[0].state = Some(ReceptionSessionState {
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
        engine_state.reception_sessions[0].report_segments[0] = Some(ReportSegmentRecord {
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

        StartReportSegmentTimerProcedure::new().start(&management_information_base, &mut engine_state, session_identifier, 1, Duration::from_secs(5));

        assert_eq!(engine_state.reception_sessions[0].report_segments[0].unwrap().timer.unwrap().expected_arrival_time, Duration::from_secs(5) + ROUND_TRIP);
        assert_eq!(outbox.length, 0);
    }
}
