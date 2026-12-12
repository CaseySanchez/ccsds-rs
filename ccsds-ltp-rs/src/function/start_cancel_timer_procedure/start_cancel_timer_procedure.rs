use core::time::Duration;

use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::start_timer;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// RFC 5326 - 6.15 Start Cancel Timer
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StartCancelTimerProcedure;

impl StartCancelTimerProcedure {
    /// RFC 5326 - 6.15 Start Cancel Timer
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.15 Start Cancel Timer
    pub fn start<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, session_identifier: SessionIdentifier, segment_type_code: SegmentTypeCode, now: Duration) {
        if segment_type_code == SegmentTypeCode::CancelSegmentFromBlockSender {
            let transmission_session_index = match engine_state.transmission_session_index(session_identifier.session_number) {
                Some(transmission_session_index) => transmission_session_index,
                None => return,
            };

            let destination_ltp_engine_identifier = match engine_state.transmission_sessions[transmission_session_index].state {
                Some(state) => state.destination_ltp_engine_identifier,
                None => return,
            };

            let timer = start_timer(management_information_base, engine_state, destination_ltp_engine_identifier, now);

            if let Some(cancellation) = engine_state.transmission_sessions[transmission_session_index].state.as_mut().and_then(|state| state.cancellation.as_mut()) {
                cancellation.timer = timer;
            }
        } else if segment_type_code == SegmentTypeCode::CancelSegmentFromBlockReceiver {
            let reception_session_index = match engine_state.reception_session_index(session_identifier) {
                Some(reception_session_index) => reception_session_index,
                None => return,
            };

            let timer = start_timer(management_information_base, engine_state, session_identifier.session_originator, now);

            if let Some(cancellation) = engine_state.reception_sessions[reception_session_index].state.as_mut().and_then(|state| state.cancellation.as_mut()) {
                cancellation.timer = timer;
            }
        }
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::queue_cancel_segment_from_block_sender;
    use crate::function::start_cancel_timer_procedure::start_cancel_timer_procedure::StartCancelTimerProcedure;
    use crate::function::test::CLIENT_SERVICE_IDENTIFIER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::ROUND_TRIP;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRandomNumberGenerator;
    use crate::function::test::test_engine_state;
    use crate::function::transmission_request_procedure::transmission_request_procedure::TransmissionRequestProcedure;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;

    #[test]
    fn starts_the_cancel_timer() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let session_identifier = TransmissionRequestProcedure::new()
            .request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &[1], 1).unwrap(), &mut outbox)
            .unwrap();

        queue_cancel_segment_from_block_sender(&management_information_base, &mut engine_state, 0, ReasonCode::ClientServiceCanceledSession).unwrap();
        StartCancelTimerProcedure::new().start(&management_information_base, &mut engine_state, session_identifier, SegmentTypeCode::CancelSegmentFromBlockSender, Duration::from_secs(1));

        assert_eq!(engine_state.transmission_sessions[0].state.unwrap().cancellation.unwrap().timer.unwrap().expected_arrival_time, Duration::from_secs(1) + ROUND_TRIP);
    }
}
