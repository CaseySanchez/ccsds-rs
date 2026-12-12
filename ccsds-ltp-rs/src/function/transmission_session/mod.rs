use crate::function::Cancellation;
use crate::function::Timer;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

pub mod transmission_session;

/// RFC 5326 - 6.2 Start Checkpoint Timer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checkpoint {
    pub checkpoint_serial_number: u64,
    pub report_serial_number: u64,
    pub lower_bound: u64,
    pub upper_bound: u64,
    pub segment_type_code: SegmentTypeCode,
    pub transmission_count: u64,
    pub timer: Option<Timer>,
}

/// RFC 5326 - 8.1 Sender
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransmissionSessionState {
    pub session_identifier: SessionIdentifier,
    pub destination_client_service_identifier: u64,
    pub destination_ltp_engine_identifier: u64,
    pub block_length: u64,
    pub red_part_length: u64,
    pub next_checkpoint_serial_number: u64,
    pub data_segment_dequeued: bool,
    pub end_of_block_dequeued: bool,
    pub retransmission_cycles: u64,
    pub cancellation: Option<Cancellation>,
}
