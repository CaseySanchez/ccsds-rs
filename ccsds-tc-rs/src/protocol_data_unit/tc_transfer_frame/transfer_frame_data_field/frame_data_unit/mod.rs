pub mod segment_header;
pub mod frame_data_unit;
pub mod frame_data_unit_mut;

use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SegmentHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameDataUnitError {
    InvalidLength,
    SegmentHeaderError(SegmentHeaderError),
}
