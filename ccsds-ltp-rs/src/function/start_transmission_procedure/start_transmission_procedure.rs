pub use crate::function::start_transmission_procedure::DequeuedSegment;

use crate::function::ProcedureError;
use crate::function::engine_state::QueuedSegment;
use crate::function::engine_state::engine_state::EngineState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::scope_list::Scope;
use crate::protocol_data_unit::segment::cancel_segment::cancel_segment::CancelSegment;
use crate::protocol_data_unit::segment::data_segment::data_segment::DataSegment;
use crate::protocol_data_unit::segment::extension::extensions::Extensions;
use crate::protocol_data_unit::segment::report_acknowledgment_segment::report_acknowledgment_segment::ReportAcknowledgmentSegment;
use crate::protocol_data_unit::segment::report_segment::reception_claims::ReceptionClaims;
use crate::protocol_data_unit::segment::report_segment::report_segment::ReportSegment;
use crate::protocol_data_unit::segment::segment::Segment;
use crate::protocol_data_unit::segment::segment::SegmentContent;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::segment_header::SegmentHeader;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// RFC 5326 - 6.1 Start Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StartTransmissionProcedure;

impl StartTransmissionProcedure {
    /// RFC 5326 - 6.1 Start Transmission
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.1 Start Transmission
    pub fn start<Address: Copy>(&self, engine_state: &mut EngineState<'_, Address>, remote_engine_identifier: u64) -> Result<(), ProcedureError> {
        let mut remote_engine_state = engine_state.remote_engine_state(remote_engine_identifier);

        remote_engine_state.transmission_started = true;

        match engine_state.set_remote_engine_state(remote_engine_state) {
            Ok(()) => Ok(()),
            Err(error) => Err(ProcedureError::from(error)),
        }
    }

    /// RFC 5326 - 6.1 Start Transmission
    pub fn dequeue<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, engine_state: &mut EngineState<'_, Mib::Address>, authentication_overhead: impl Fn(u64) -> usize, buffer: &mut [u8]) -> Result<Option<DequeuedSegment<Mib::Address>>, ProcedureError> {
        while let Some(queue_entry_index) = engine_state.next_queue_entry_index() {
            let queue_entry = match engine_state.queue[queue_entry_index] {
                Some(queue_entry) => queue_entry,
                None => return Ok(None),
            };

            engine_state.queue[queue_entry_index] = None;

            let maximum_segment_length = match queue_entry.remote_engine_identifier.and_then(|remote_engine_identifier| management_information_base.remote_engine_configuration_information(remote_engine_identifier)) {
                Some(remote_engine_configuration_information) => remote_engine_configuration_information.maximum_segment_length.saturating_sub(authentication_overhead(remote_engine_configuration_information.remote_engine_identifier)).min(buffer.len()),
                None => buffer.len(),
            };

            let encoded = match queue_entry.queued_segment {
                QueuedSegment::DataSegment {
                    session_number,
                    scope,
                    final_segment_type_code,
                    checkpoint_serial_number,
                    report_serial_number,
                } => {
                    let transmission_session_index = match engine_state.transmission_sessions.iter().position(|transmission_session| matches!(transmission_session.state, Some(state) if state.session_identifier.session_number == session_number)) {
                        Some(transmission_session_index) => transmission_session_index,
                        None => continue,
                    };

                    let transmission_session = &mut engine_state.transmission_sessions[transmission_session_index];

                    let state = match transmission_session.state.as_mut() {
                        Some(state) => state,
                        None => continue,
                    };

                    state.data_segment_dequeued = true;

                    let session_identifier = state.session_identifier;
                    let client_service_identifier = state.destination_client_service_identifier;
                    let mut length = (scope.upper_bound - scope.lower_bound).min(maximum_segment_length as u64);

                    loop {
                        let final_segment = scope.lower_bound + length == scope.upper_bound;

                        let (segment_type_code, segment_checkpoint_serial_number, segment_report_serial_number) = if final_segment {
                            (final_segment_type_code, checkpoint_serial_number, report_serial_number)
                        } else if final_segment_type_code.is_red_data() {
                            (SegmentTypeCode::RedData, None, None)
                        } else {
                            (SegmentTypeCode::GreenData, None, None)
                        };

                        let data_start = scope.lower_bound as usize;
                        let data_end = data_start + length as usize;
                        let segment = Segment::new(
                            SegmentHeader::new(segment_type_code, session_identifier, Extensions::Decoded(&[])),
                            SegmentContent::DataSegment(DataSegment::new(client_service_identifier, scope.lower_bound, segment_checkpoint_serial_number, segment_report_serial_number, &transmission_session.block[data_start..data_end])),
                            Extensions::Decoded(&[]),
                        );
                        let encoded_length = segment.encoded_length();

                        if encoded_length > maximum_segment_length {
                            let excess = (encoded_length - maximum_segment_length) as u64;

                            if excess >= length {
                                return Err(ProcedureError::MaximumSegmentLengthTooSmall);
                            }

                            length -= excess;

                            continue;
                        }

                        let segment_length = match segment.encode(buffer) {
                            Ok(segment_length) => segment_length,
                            Err(error) => return Err(ProcedureError::SegmentError(error)),
                        };

                        if !final_segment {
                            let mut remaining = queue_entry;

                            remaining.queued_segment = QueuedSegment::DataSegment {
                                session_number,
                                scope: Scope::new(scope.lower_bound + length, scope.upper_bound),
                                final_segment_type_code,
                                checkpoint_serial_number,
                                report_serial_number,
                            };

                            engine_state.queue[queue_entry_index] = Some(remaining);
                        }

                        break (segment_length, segment_type_code, session_identifier, Some(Scope::new(scope.lower_bound, scope.lower_bound + length)), segment_checkpoint_serial_number, segment_report_serial_number);
                    }
                },
                QueuedSegment::CheckpointRetransmission { session_number, checkpoint_serial_number } => {
                    let transmission_session = match engine_state.transmission_sessions.iter().find(|transmission_session| matches!(transmission_session.state, Some(state) if state.session_identifier.session_number == session_number)) {
                        Some(transmission_session) => transmission_session,
                        None => continue,
                    };

                    let state = match transmission_session.state {
                        Some(state) => state,
                        None => continue,
                    };

                    let checkpoint = match transmission_session.checkpoint_index(checkpoint_serial_number).and_then(|checkpoint_index| transmission_session.checkpoints[checkpoint_index]) {
                        Some(checkpoint) => checkpoint,
                        None => continue,
                    };

                    let data_start = checkpoint.lower_bound as usize;
                    let data_end = checkpoint.upper_bound as usize;
                    let segment = Segment::new(
                        SegmentHeader::new(checkpoint.segment_type_code, state.session_identifier, Extensions::Decoded(&[])),
                        SegmentContent::DataSegment(DataSegment::new(
                            state.destination_client_service_identifier,
                            checkpoint.lower_bound,
                            Some(checkpoint.checkpoint_serial_number),
                            Some(checkpoint.report_serial_number),
                            &transmission_session.block[data_start..data_end],
                        )),
                        Extensions::Decoded(&[]),
                    );

                    match segment.encode(buffer) {
                        Ok(segment_length) => (
                            segment_length,
                            checkpoint.segment_type_code,
                            state.session_identifier,
                            Some(Scope::new(checkpoint.lower_bound, checkpoint.upper_bound)),
                            Some(checkpoint.checkpoint_serial_number),
                            Some(checkpoint.report_serial_number),
                        ),
                        Err(error) => return Err(ProcedureError::SegmentError(error)),
                    }
                },
                QueuedSegment::ReportSegment { session_identifier, report_serial_number } => {
                    let reception_session = match engine_state.reception_sessions.iter().find(|reception_session| matches!(reception_session.state, Some(state) if state.session_identifier == session_identifier)) {
                        Some(reception_session) => reception_session,
                        None => continue,
                    };

                    let report_segment = match reception_session.report_segment_index(report_serial_number).and_then(|report_segment_index| reception_session.report_segments[report_segment_index]) {
                        Some(report_segment) => report_segment,
                        None => continue,
                    };

                    let segment = Segment::new(
                        SegmentHeader::new(SegmentTypeCode::ReportSegment, session_identifier, Extensions::Decoded(&[])),
                        SegmentContent::ReportSegment(ReportSegment::new(
                            report_segment.report_serial_number,
                            report_segment.checkpoint_serial_number,
                            report_segment.upper_bound,
                            report_segment.lower_bound,
                            ReceptionClaims::Decoded(reception_session.reception_claims_of(&report_segment)),
                        )),
                        Extensions::Decoded(&[]),
                    );

                    match segment.encode(buffer) {
                        Ok(segment_length) => (segment_length, SegmentTypeCode::ReportSegment, session_identifier, None, None, Some(report_serial_number)),
                        Err(error) => return Err(ProcedureError::SegmentError(error)),
                    }
                },
                QueuedSegment::ReportAcknowledgmentSegment { session_identifier, report_serial_number } => {
                    let segment = Segment::new(
                        SegmentHeader::new(SegmentTypeCode::ReportAcknowledgmentSegment, session_identifier, Extensions::Decoded(&[])),
                        SegmentContent::ReportAcknowledgmentSegment(ReportAcknowledgmentSegment::new(report_serial_number)),
                        Extensions::Decoded(&[]),
                    );

                    match segment.encode(buffer) {
                        Ok(segment_length) => (segment_length, SegmentTypeCode::ReportAcknowledgmentSegment, session_identifier, None, None, Some(report_serial_number)),
                        Err(error) => return Err(ProcedureError::SegmentError(error)),
                    }
                },
                QueuedSegment::CancelSegment {
                    session_identifier,
                    segment_type_code,
                    reason_code,
                } => {
                    let segment = Segment::new(SegmentHeader::new(segment_type_code, session_identifier, Extensions::Decoded(&[])), SegmentContent::CancelSegment(CancelSegment::new(reason_code)), Extensions::Decoded(&[]));

                    match segment.encode(buffer) {
                        Ok(segment_length) => (segment_length, segment_type_code, session_identifier, None, None, None),
                        Err(error) => return Err(ProcedureError::SegmentError(error)),
                    }
                },
                QueuedSegment::CancelAcknowledgmentSegment { session_identifier, segment_type_code } => {
                    let segment = Segment::new(SegmentHeader::new(segment_type_code, session_identifier, Extensions::Decoded(&[])), SegmentContent::CancelAcknowledgmentSegment, Extensions::Decoded(&[]));

                    match segment.encode(buffer) {
                        Ok(segment_length) => (segment_length, segment_type_code, session_identifier, None, None, None),
                        Err(error) => return Err(ProcedureError::SegmentError(error)),
                    }
                },
            };

            let (length, segment_type_code, session_identifier, scope, checkpoint_serial_number, report_serial_number): (usize, SegmentTypeCode, SessionIdentifier, Option<Scope>, Option<u64>, Option<u64>) = encoded;

            return Ok(Some(DequeuedSegment {
                remote_engine_identifier: queue_entry.remote_engine_identifier,
                underlying_communication_protocols_address: queue_entry.underlying_communication_protocols_address,
                length,
                segment_type_code,
                session_identifier,
                scope,
                checkpoint_serial_number,
                report_serial_number,
            }));
        }

        Ok(None)
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::scope_list::Scope;
    use crate::function::start_transmission_procedure::start_transmission_procedure::StartTransmissionProcedure;
    use crate::function::test::CLIENT_SERVICE_IDENTIFIER;
    use crate::function::test::INITIAL_SERIAL_NUMBER;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRandomNumberGenerator;
    use crate::function::test::test_engine_state;
    use crate::function::transmission_request_procedure::transmission_request_procedure::TransmissionRequestProcedure;
    use crate::protocol_data_unit::segment::segment::Segment;
    use crate::protocol_data_unit::segment::segment::SegmentContent;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;

    #[test]
    fn dequeues_segments_only_after_transmission_starts() {
        test_engine_state!(engine_state, outbox);

        let mut management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = StartTransmissionProcedure::new();
        let data = [1u8; 20];
        let mut buffer = [0u8; 64];

        management_information_base.maximum_segment_length = 16;

        TransmissionRequestProcedure::new()
            .request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &data, 15).unwrap(), &mut outbox)
            .unwrap();

        assert_eq!(procedure.dequeue(&management_information_base, &mut engine_state, |_| 0, &mut buffer), Ok(None));
        assert_eq!(procedure.start(&mut engine_state, REMOTE_ENGINE_IDENTIFIER), Ok(()));

        let mut segment_type_codes = [None; 5];
        let mut offset_end = 0;

        for segment_type_code in segment_type_codes.iter_mut() {
            let dequeued_segment = procedure.dequeue(&management_information_base, &mut engine_state, |_| 0, &mut buffer).unwrap().unwrap();
            let (segment, segment_length) = Segment::decode(&buffer[..dequeued_segment.length]).unwrap();

            assert!(dequeued_segment.length <= 16);
            assert_eq!(segment_length, dequeued_segment.length);
            assert_eq!(dequeued_segment.underlying_communication_protocols_address, REMOTE_ENGINE_IDENTIFIER as u16);
            assert_eq!(segment.segment_header.session_identifier, SessionIdentifier::new(LOCAL_ENGINE_IDENTIFIER, 1));

            match segment.segment_content {
                SegmentContent::DataSegment(data_segment) => {
                    assert_eq!(data_segment.offset, offset_end);
                    offset_end += data_segment.length();
                },
                _ => panic!("expected a data segment"),
            }

            *segment_type_code = Some(dequeued_segment.segment_type_code);

            if dequeued_segment.segment_type_code.is_end_of_block() {
                break;
            }
        }

        assert_eq!(offset_end, 20);
        assert_eq!(
            segment_type_codes,
            [Some(SegmentTypeCode::RedData), Some(SegmentTypeCode::RedData), Some(SegmentTypeCode::RedDataCheckpointEndOfRedPart), Some(SegmentTypeCode::GreenDataEndOfBlock), None]
        );
        assert!(engine_state.transmission_sessions[0].state.unwrap().data_segment_dequeued);
        assert_eq!(procedure.dequeue(&management_information_base, &mut engine_state, |_| 0, &mut buffer), Ok(None));
    }

    #[test]
    fn dequeues_control_segments_and_checkpoint_retransmissions() {
        test_engine_state!(engine_state, outbox);

        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = StartTransmissionProcedure::new();
        let mut buffer = [0u8; 64];

        TransmissionRequestProcedure::new()
            .request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &[7, 8], 2).unwrap(), &mut outbox)
            .unwrap();
        procedure.start(&mut engine_state, REMOTE_ENGINE_IDENTIFIER).unwrap();

        let dequeued_segment = procedure.dequeue(&management_information_base, &mut engine_state, |_| 0, &mut buffer).unwrap().unwrap();

        assert_eq!(dequeued_segment.segment_type_code, SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock);
        assert_eq!(dequeued_segment.checkpoint_serial_number, Some(INITIAL_SERIAL_NUMBER));
        assert_eq!(dequeued_segment.scope, Some(Scope::new(0, 2)));

        engine_state.transmission_sessions[0].checkpoints[0] = Some(crate::function::transmission_session::Checkpoint {
            checkpoint_serial_number: INITIAL_SERIAL_NUMBER,
            report_serial_number: 0,
            lower_bound: 0,
            upper_bound: 2,
            segment_type_code: SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock,
            transmission_count: 1,
            timer: None,
        });
        engine_state
            .enqueue(
                Some(REMOTE_ENGINE_IDENTIFIER),
                2,
                QueuedSegment::CheckpointRetransmission {
                    session_number: 1,
                    checkpoint_serial_number: INITIAL_SERIAL_NUMBER,
                },
            )
            .unwrap();
        engine_state
            .enqueue(
                None,
                2,
                QueuedSegment::ReportAcknowledgmentSegment {
                    session_identifier: SessionIdentifier::new(2, 5),
                    report_serial_number: 3,
                },
            )
            .unwrap();

        let retransmitted = procedure.dequeue(&management_information_base, &mut engine_state, |_| 0, &mut buffer).unwrap().unwrap();
        let (segment, _) = Segment::decode(&buffer[..retransmitted.length]).unwrap();

        assert_eq!(retransmitted.segment_type_code, SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock);
        assert!(matches!(segment.segment_content, SegmentContent::DataSegment(data_segment) if data_segment.client_service_data == [7, 8]));
        assert_eq!(procedure.dequeue(&management_information_base, &mut engine_state, |_| 0, &mut buffer).unwrap().unwrap().segment_type_code, SegmentTypeCode::ReportAcknowledgmentSegment);
    }

    #[test]
    fn rejects_a_maximum_segment_length_too_small_for_data() {
        test_engine_state!(engine_state, outbox);

        let mut management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = StartTransmissionProcedure::new();
        let mut buffer = [0u8; 64];

        management_information_base.maximum_segment_length = 4;

        TransmissionRequestProcedure::new()
            .request(&management_information_base, &mut TestRandomNumberGenerator, &mut engine_state, &TransmissionRequest::new(CLIENT_SERVICE_IDENTIFIER, REMOTE_ENGINE_IDENTIFIER, &[1], 1).unwrap(), &mut outbox)
            .unwrap();
        procedure.start(&mut engine_state, REMOTE_ENGINE_IDENTIFIER).unwrap();

        assert_eq!(procedure.dequeue(&management_information_base, &mut engine_state, |_| 0, &mut buffer), Err(ProcedureError::MaximumSegmentLengthTooSmall));
    }
}
