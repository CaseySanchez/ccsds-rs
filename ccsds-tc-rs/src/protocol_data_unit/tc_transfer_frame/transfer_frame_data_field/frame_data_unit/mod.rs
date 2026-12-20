pub mod segment_header;
pub mod frame_data_unit;
pub mod frame_data_unit_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameDataUnitError {
    InvalidLength,
}
