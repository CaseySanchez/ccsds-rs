use crate::function::scope_list::Scope;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

pub mod start_transmission_procedure;

/// RFC 5326 - 5 Requirements from the Operating Environment
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DequeuedSegment<Address> {
    pub remote_engine_identifier: Option<u64>,
    pub underlying_communication_protocols_address: Address,
    pub length: usize,
    pub segment_type_code: SegmentTypeCode,
    pub session_identifier: SessionIdentifier,
    pub scope: Option<Scope>,
    pub checkpoint_serial_number: Option<u64>,
    pub report_serial_number: Option<u64>,
}
