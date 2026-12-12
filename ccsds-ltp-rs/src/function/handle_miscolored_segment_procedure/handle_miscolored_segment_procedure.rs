use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::cancel_reception_session_with;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;

/// RFC 5326 - 6.21 Handle Miscolored Segment
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HandleMiscoloredSegmentProcedure;

impl HandleMiscoloredSegmentProcedure {
    /// RFC 5326 - 6.21 Handle Miscolored Segment
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.21 Handle Miscolored Segment
    pub fn handle<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, reception_session_index: usize, outbox: &mut IndicationOutbox<'_>) -> Result<(), ProcedureError> {
        cancel_reception_session_with(management_information_base, engine_state, reception_session_index, ReasonCode::Miscolored, outbox)
    }
}

#[cfg(test)]
mod test {
    use crate::function::EngineIndication;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::handle_miscolored_segment_procedure::handle_miscolored_segment_procedure::HandleMiscoloredSegmentProcedure;
    use crate::function::reception_session::ReceptionSessionState;
    use crate::function::test::client_service_data;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::test_engine_state;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    #[test]
    fn cancels_the_session_with_miscolored() {
        test_engine_state!(engine_state, outbox);

        let session_identifier = SessionIdentifier::new(2, 1);

        engine_state.reception_sessions[0].state = Some(ReceptionSessionState {
            session_identifier,
            client_service_identifier: 1,
            underlying_communication_protocols_address: None,
            red_part_length: None,
            block_length: None,
            highest_red_part_offset: None,
            lowest_green_part_offset: Some(0),
            last_primary_reception_report_upper_bound: None,
            next_report_serial_number: 1,
            reception_reports_issued: 0,
            red_part_delivered: false,
            cancellation: None,
        });

        assert_eq!(HandleMiscoloredSegmentProcedure::new().handle(&TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER), &mut engine_state, 0, &mut outbox), Ok(()));
        assert_eq!(
            engine_state.queue[0].unwrap().queued_segment,
            QueuedSegment::CancelSegment {
                session_identifier,
                segment_type_code: SegmentTypeCode::CancelSegmentFromBlockReceiver,
                reason_code: ReasonCode::Miscolored,
            }
        );
        assert!(outbox.iter().eq([EngineIndication::ReceptionSessionCancellation {
            session_identifier,
            reason_code: ReasonCode::Miscolored,
            client_service_data: client_service_data(0),
        }]));
    }
}
