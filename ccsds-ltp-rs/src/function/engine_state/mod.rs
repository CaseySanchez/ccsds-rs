use crate::function::scope_list::Scope;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

pub mod engine_state;

/// RFC 5326 - 6.1 Start Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteEngineState {
    pub remote_engine_identifier: u64,
    pub transmission_started: bool,
    pub reception_started: bool,
}

/// RFC 5326 - 4.1 Transmission Request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueuedSegment {
    DataSegment {
        session_number: u64,
        scope: Scope,
        final_segment_type_code: SegmentTypeCode,
        checkpoint_serial_number: Option<u64>,
        report_serial_number: Option<u64>,
    },
    CheckpointRetransmission {
        session_number: u64,
        checkpoint_serial_number: u64,
    },
    ReportSegment {
        session_identifier: SessionIdentifier,
        report_serial_number: u64,
    },
    ReportAcknowledgmentSegment {
        session_identifier: SessionIdentifier,
        report_serial_number: u64,
    },
    CancelSegment {
        session_identifier: SessionIdentifier,
        segment_type_code: SegmentTypeCode,
        reason_code: ReasonCode,
    },
    CancelAcknowledgmentSegment {
        session_identifier: SessionIdentifier,
        segment_type_code: SegmentTypeCode,
    },
}

/// RFC 5326 - 4.1 Transmission Request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueueEntry<Address> {
    pub sequence_number: u64,
    pub remote_engine_identifier: Option<u64>,
    pub underlying_communication_protocols_address: Address,
    pub queued_segment: QueuedSegment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineStateError {
    QueueFull,
    RemoteEnginePoolFull,
}
