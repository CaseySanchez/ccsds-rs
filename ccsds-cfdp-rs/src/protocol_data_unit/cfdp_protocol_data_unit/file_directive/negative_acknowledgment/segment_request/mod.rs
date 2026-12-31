pub mod segment_request;
pub mod segment_request_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentRequestError {
    InvalidLength,
}

pub const SEGMENT_REQUEST_SMALL_FILE_LENGTH: usize = 8;
pub const SEGMENT_REQUEST_LARGE_FILE_LENGTH: usize = 16;
