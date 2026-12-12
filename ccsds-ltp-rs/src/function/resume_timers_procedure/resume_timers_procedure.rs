use core::time::Duration;

use crate::function::ProcedureError;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::for_each_timer_of_remote_engine;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::nominal_remote_engine_acknowledge_transmission_time;

/// RFC 5326 - 6.6 Resume Timers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResumeTimersProcedure;

impl ResumeTimersProcedure {
    /// RFC 5326 - 6.6 Resume Timers
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.6 Resume Timers
    pub fn resume<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, remote_engine_identifier: u64, now: Duration) -> Result<(), ProcedureError> {
        let mut remote_engine_state = engine_state.remote_engine_state(remote_engine_identifier);

        remote_engine_state.reception_started = true;

        if let Err(error) = engine_state.set_remote_engine_state(remote_engine_state) {
            return Err(ProcedureError::from(error));
        }

        let remote_engine_configuration_information = management_information_base.remote_engine_configuration_information(remote_engine_identifier);

        for_each_timer_of_remote_engine(engine_state, remote_engine_identifier, |timer| {
            if !timer.suspended {
                return;
            }

            if let Some(remote_engine_configuration_information) = remote_engine_configuration_information.as_ref() {
                let nominal_remote_engine_acknowledge_transmission_time = nominal_remote_engine_acknowledge_transmission_time(timer, remote_engine_configuration_information);
                let transmission_delay_interval = now.saturating_sub(nominal_remote_engine_acknowledge_transmission_time);

                timer.expected_arrival_time += transmission_delay_interval;
            }

            timer.suspended = false;
        });

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::Timer;
    use crate::function::resume_timers_procedure::resume_timers_procedure::ResumeTimersProcedure;
    use crate::function::test::CLIENT_SERVICE_IDENTIFIER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRandomNumberGenerator;
    use crate::function::test::test_engine_state;
    use crate::function::transmission_request_procedure::transmission_request_procedure::TransmissionRequestProcedure;
    use crate::function::transmission_session::Checkpoint;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;

    #[test]
    fn resumes_timers_with_the_transmission_delay_interval() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);

        TransmissionRequestProcedure::new()
            .request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &[1], 1).unwrap(), &mut outbox)
            .unwrap();

        for (index, now) in [Duration::from_secs(10), Duration::from_secs(13)].into_iter().enumerate() {
            engine_state.transmission_sessions[0].checkpoints[0] = Some(Checkpoint {
                checkpoint_serial_number: 1,
                report_serial_number: 0,
                lower_bound: 0,
                upper_bound: 1,
                segment_type_code: SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock,
                transmission_count: 1,
                timer: Some(Timer {
                    transmission_time: Duration::from_secs(10),
                    expected_arrival_time: Duration::from_secs(14),
                    suspended: true,
                }),
            });

            assert_eq!(ResumeTimersProcedure::new().resume(&management_information_base, &mut engine_state, REMOTE_ENGINE_IDENTIFIER, now), Ok(()));

            let timer = engine_state.transmission_sessions[0].checkpoints[0].unwrap().timer.unwrap();

            assert!(!timer.suspended);
            assert_eq!(timer.expected_arrival_time, [Duration::from_secs(14), Duration::from_secs(15)][index]);
        }
    }
}
