use crate::function::Cancellation;
use crate::function::Timer;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

pub mod reception_session;

/// RFC 5326 - 6.11 Send Reception Report
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportSegmentRecord {
    pub report_serial_number: u64,
    pub checkpoint_serial_number: u64,
    pub upper_bound: u64,
    pub lower_bound: u64,
    pub reception_claims_start: usize,
    pub reception_claims_end: usize,
    pub transmission_count: u64,
    pub timer: Option<Timer>,
    pub acknowledged: bool,
}

/// RFC 5326 - 8.2 Receiver
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceptionSessionState<Address> {
    pub session_identifier: SessionIdentifier,
    pub client_service_identifier: u64,
    pub underlying_communication_protocols_address: Option<Address>,
    pub red_part_length: Option<u64>,
    pub block_length: Option<u64>,
    pub highest_red_part_offset: Option<u64>,
    pub lowest_green_part_offset: Option<u64>,
    pub last_primary_reception_report_upper_bound: Option<u64>,
    pub next_report_serial_number: u64,
    pub reception_reports_issued: u64,
    pub red_part_delivered: bool,
    pub cancellation: Option<Cancellation>,
}
