pub mod segment_request;

pub mod negative_acknowledgment;
pub mod negative_acknowledgment_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NegativeAcknowledgmentError {
    InvalidLength,
}
