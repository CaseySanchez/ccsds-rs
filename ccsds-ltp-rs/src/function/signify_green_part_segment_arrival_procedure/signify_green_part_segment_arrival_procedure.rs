use crate::function::EngineIndication;
use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::engine_state::engine_state::EngineState;
use crate::protocol_data_unit::segment::data_segment::data_segment::DataSegment;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;

/// RFC 5326 - 6.10 Signify Green-Part Segment Arrival
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SignifyGreenPartSegmentArrivalProcedure;

impl SignifyGreenPartSegmentArrivalProcedure {
    /// RFC 5326 - 6.10 Signify Green-Part Segment Arrival
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.10 Signify Green-Part Segment Arrival
    pub fn signify<Address: Copy>(&self, engine_state: &EngineState<'_, Address>, reception_session_index: usize, segment_type_code: SegmentTypeCode, data_segment: &DataSegment<'_>, outbox: &mut IndicationOutbox<'_>) -> Result<(), ProcedureError> {
        let session_identifier = match engine_state.reception_sessions[reception_session_index].state {
            Some(state) => state.session_identifier,
            None => return Err(ProcedureError::UnknownSession),
        };

        outbox.push(EngineIndication::GreenPartSegmentArrival {
            session_identifier,
            offset: data_segment.offset,
            end_of_block: segment_type_code.is_end_of_block(),
            source_ltp_engine_identifier: session_identifier.session_originator,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::function::EngineIndication;
    use crate::function::reception_session::ReceptionSessionState;
    use crate::function::signify_green_part_segment_arrival_procedure::signify_green_part_segment_arrival_procedure::SignifyGreenPartSegmentArrivalProcedure;
    use crate::function::test::test_engine_state;
    use crate::protocol_data_unit::segment::data_segment::data_segment::DataSegment;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    #[test]
    fn signifies_green_part_segment_arrival() {
        test_engine_state!(engine_state, outbox);

        let session_identifier = SessionIdentifier::new(2, 1);

        engine_state.reception_sessions[0].state = Some(ReceptionSessionState {
            session_identifier,
            client_service_identifier: 1,
            underlying_communication_protocols_address: None,
            red_part_length: None,
            block_length: None,
            highest_red_part_offset: None,
            lowest_green_part_offset: Some(3),
            last_primary_reception_report_upper_bound: None,
            next_report_serial_number: 1,
            reception_reports_issued: 0,
            red_part_delivered: false,
            cancellation: None,
        });

        assert_eq!(
            SignifyGreenPartSegmentArrivalProcedure::new().signify(&engine_state, 0, SegmentTypeCode::GreenDataEndOfBlock, &DataSegment::new(1, 3, None, None, &[9]), &mut outbox),
            Ok(())
        );
        assert!(outbox.iter().eq([EngineIndication::GreenPartSegmentArrival {
            session_identifier,
            offset: 3,
            end_of_block: true,
            source_ltp_engine_identifier: 2,
        }]));
    }
}
