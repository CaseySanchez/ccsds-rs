use crate::protocol_data_unit::segment::cancel_segment::CancelSegmentError;
use crate::protocol_data_unit::segment::data_segment::DataSegmentError;
use crate::protocol_data_unit::segment::extension::ExtensionError;
use crate::protocol_data_unit::segment::report_acknowledgment_segment::ReportAcknowledgmentSegmentError;
use crate::protocol_data_unit::segment::report_segment::ReportSegmentError;
use crate::protocol_data_unit::segment::segment_header::SegmentHeaderError;

pub mod cancel_segment;
pub mod data_segment;
pub mod extension;
pub mod report_acknowledgment_segment;
pub mod report_segment;
pub mod segment;
pub mod segment_header;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentError {
    InvalidLength,
    SegmentContentMismatch,
    SegmentHeaderError(SegmentHeaderError),
    DataSegmentError(DataSegmentError),
    ReportSegmentError(ReportSegmentError),
    ReportAcknowledgmentSegmentError(ReportAcknowledgmentSegmentError),
    CancelSegmentError(CancelSegmentError),
    ExtensionError(ExtensionError),
}
