use core::time::Duration;

use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::cancel_transmission_session_with;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::start_timer;
use crate::function::start_transmission_procedure::DequeuedSegment;
use crate::function::transmission_session::Checkpoint;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;

/// RFC 5326 - 6.2 Start Checkpoint Timer
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StartCheckpointTimerProcedure;

impl StartCheckpointTimerProcedure {
    /// RFC 5326 - 6.2 Start Checkpoint Timer
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.2 Start Checkpoint Timer
    pub fn start<Mib: ManagementInformationBase>(
        &self,
        management_information_base: &Mib,
        engine_state: &mut EngineState<'_, Mib::Address>,
        dequeued_segment: &DequeuedSegment<Mib::Address>,
        now: Duration,
        outbox: &mut IndicationOutbox<'_>,
    ) -> Result<(), ProcedureError> {
        let (checkpoint_serial_number, report_serial_number, scope) = match (dequeued_segment.checkpoint_serial_number, dequeued_segment.report_serial_number, dequeued_segment.scope) {
            (Some(checkpoint_serial_number), Some(report_serial_number), Some(scope)) => (checkpoint_serial_number, report_serial_number, scope),
            _ => return Ok(()),
        };

        let transmission_session_index = match engine_state.transmission_session_index(dequeued_segment.session_identifier.session_number) {
            Some(transmission_session_index) => transmission_session_index,
            None => return Ok(()),
        };

        let destination_ltp_engine_identifier = match engine_state.transmission_sessions[transmission_session_index].state {
            Some(state) => state.destination_ltp_engine_identifier,
            None => return Ok(()),
        };

        let timer = start_timer(management_information_base, engine_state, destination_ltp_engine_identifier, now);
        let transmission_session = &mut engine_state.transmission_sessions[transmission_session_index];

        if let Some(checkpoint_index) = transmission_session.checkpoint_index(checkpoint_serial_number)
            && let Some(checkpoint) = transmission_session.checkpoints[checkpoint_index].as_mut()
        {
            checkpoint.timer = timer;

            return Ok(());
        }

        match transmission_session.checkpoints.iter_mut().find(|checkpoint| checkpoint.is_none()) {
            Some(checkpoint) => {
                *checkpoint = Some(Checkpoint {
                    checkpoint_serial_number,
                    report_serial_number,
                    lower_bound: scope.lower_bound,
                    upper_bound: scope.upper_bound,
                    segment_type_code: dequeued_segment.segment_type_code,
                    transmission_count: 1,
                    timer,
                });

                Ok(())
            },
            None => cancel_transmission_session_with(management_information_base, engine_state, transmission_session_index, ReasonCode::SystemErrorCondition, outbox),
        }
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::EngineIndication;
    use crate::function::start_checkpoint_timer_procedure::start_checkpoint_timer_procedure::StartCheckpointTimerProcedure;
    use crate::function::start_transmission_procedure::start_transmission_procedure::StartTransmissionProcedure;
    use crate::function::test::CLIENT_SERVICE_IDENTIFIER;
    use crate::function::test::INITIAL_SERIAL_NUMBER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::ROUND_TRIP;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRandomNumberGenerator;
    use crate::function::test::client_service_data;
    use crate::function::test::test_engine_state;
    use crate::function::transmission_request_procedure::transmission_request_procedure::TransmissionRequestProcedure;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;

    #[test]
    fn starts_and_restarts_the_checkpoint_timer() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = StartCheckpointTimerProcedure::new();
        let mut buffer = [0u8; 64];

        TransmissionRequestProcedure::new()
            .request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &[1, 2], 2).unwrap(), &mut outbox)
            .unwrap();
        StartTransmissionProcedure::new().start(&mut engine_state, REMOTE_ENGINE_IDENTIFIER).unwrap();

        let dequeued_segment = StartTransmissionProcedure::new().dequeue(&management_information_base, &mut engine_state, |_| 0, &mut buffer).unwrap().unwrap();

        assert_eq!(procedure.start(&management_information_base, &mut engine_state, &dequeued_segment, Duration::from_secs(10), &mut outbox), Ok(()));

        let checkpoint = engine_state.transmission_sessions[0].checkpoints[0].unwrap();

        assert_eq!(checkpoint.checkpoint_serial_number, INITIAL_SERIAL_NUMBER);
        assert_eq!(checkpoint.transmission_count, 1);
        assert_eq!(checkpoint.timer.unwrap().expected_arrival_time, Duration::from_secs(10) + ROUND_TRIP);
        assert_eq!(procedure.start(&management_information_base, &mut engine_state, &dequeued_segment, Duration::from_secs(20), &mut outbox), Ok(()));
        assert_eq!(engine_state.transmission_sessions[0].checkpoints[0].unwrap().timer.unwrap().expected_arrival_time, Duration::from_secs(20) + ROUND_TRIP);
        assert!(engine_state.transmission_sessions[0].checkpoints[1].is_none());

        let mut new_checkpoint = dequeued_segment;

        for checkpoint_serial_number in 1..=4 {
            new_checkpoint.checkpoint_serial_number = Some(INITIAL_SERIAL_NUMBER + checkpoint_serial_number);
            procedure.start(&management_information_base, &mut engine_state, &new_checkpoint, Duration::from_secs(20), &mut outbox).unwrap();
        }

        assert!(outbox.iter().any(|indication| indication
            == EngineIndication::TransmissionSessionCancellation {
                session_identifier: dequeued_segment.session_identifier,
                reason_code: ReasonCode::SystemErrorCondition,
                client_service_data: client_service_data(2),
            }));
    }
}
