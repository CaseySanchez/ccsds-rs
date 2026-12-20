use crate::function::cancel_reception_session;
use crate::function::cancel_transmission_session;
use crate::function::engine_state::engine_state::EngineState;

/// RFC 5326 - 6.19 Cancel Session
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CancelSessionProcedure;

impl CancelSessionProcedure {
    /// RFC 5326 - 6.19 Cancel Session
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.19 Cancel Session
    pub fn cancel_transmission_session<Address: Copy>(&self, engine_state: &mut EngineState<'_, Address>, transmission_session_index: usize) {
        cancel_transmission_session(engine_state, transmission_session_index);
    }

    /// RFC 5326 - 6.19 Cancel Session
    pub fn cancel_reception_session<Address: Copy>(&self, engine_state: &mut EngineState<'_, Address>, reception_session_index: usize) {
        cancel_reception_session(engine_state, reception_session_index);
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;
    use crate::function::Timer;
    use crate::function::cancel_session_procedure::cancel_session_procedure::CancelSessionProcedure;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::scope_list::Scope;
    use crate::function::test::INITIAL_SERIAL_NUMBER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::test_engine_state;
    use crate::function::test::transmission_session_state;
    use crate::function::transmission_session::Checkpoint;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;

    #[test]
    fn deletes_queued_segments_and_timers() {
        test_engine_state!(engine_state, outbox);

        let state = transmission_session_state(40, 40);

        engine_state.transmission_sessions[0].state = Some(state);
        engine_state.transmission_sessions[0].checkpoints[0] = Some(Checkpoint {
            checkpoint_serial_number: INITIAL_SERIAL_NUMBER,
            report_serial_number: 0,
            lower_bound: 0,
            upper_bound: 40,
            segment_type_code: SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock,
            transmission_count: 1,
            timer: Some(Timer {
                transmission_time: Duration::ZERO,
                expected_arrival_time: Duration::from_secs(4),
                suspended: false,
            }),
        });
        engine_state
            .enqueue(
                Some(REMOTE_ENGINE_IDENTIFIER),
                2,
                QueuedSegment::DataSegment {
                    session_number: 1,
                    scope: Scope::new(0, 40),
                    final_segment_type_code: SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock,
                    checkpoint_serial_number: Some(INITIAL_SERIAL_NUMBER),
                    report_serial_number: Some(0),
                },
            )
            .unwrap();

        CancelSessionProcedure::new().cancel_transmission_session(&mut engine_state, 0);

        assert!(engine_state.queue[0].is_none());
        assert!(engine_state.transmission_sessions[0].checkpoints[0].is_none());
        assert!(outbox.iter().next().is_none());
    }
}
