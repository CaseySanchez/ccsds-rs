pub mod store_and_forward_overlay_request;
pub mod store_and_forward_overlay_request_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreAndForwardOverlayRequestError {
    InvalidLength,
    LengthMismatch,
    InvalidSpare,
}

pub const STORE_AND_FORWARD_OVERLAY_REQUEST_MINIMUM_LENGTH: usize = 7;
pub const STORE_AND_FORWARD_OVERLAY_REQUEST_MAXIMUM_LENGTH: usize = 250;

pub const TRACE_CONTROL_FLAG_NO_TRACE_REQUESTED: u8 = 0;
pub const TRACE_CONTROL_FLAG_TRACE_TOWARD_SOURCE_ONLY: u8 = 1;
pub const TRACE_CONTROL_FLAG_TRACE_TOWARD_DESTINATION_ONLY: u8 = 2;
pub const TRACE_CONTROL_FLAG_TRACE_IN_BOTH_DIRECTIONS: u8 = 3;

/// CCSDS 727.0-B-5 - B2.4.2 SFO Request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceControlFlag {
    NoTraceRequested,
    TraceTowardSourceOnly,
    TraceTowardDestinationOnly,
    TraceInBothDirections,
}

impl TryFrom<u8> for TraceControlFlag {
    type Error = u8;

    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    fn try_from(trace_control_flag: u8) -> Result<Self, Self::Error> {
        match trace_control_flag {
            TRACE_CONTROL_FLAG_NO_TRACE_REQUESTED => Ok(TraceControlFlag::NoTraceRequested),
            TRACE_CONTROL_FLAG_TRACE_TOWARD_SOURCE_ONLY => Ok(TraceControlFlag::TraceTowardSourceOnly),
            TRACE_CONTROL_FLAG_TRACE_TOWARD_DESTINATION_ONLY => Ok(TraceControlFlag::TraceTowardDestinationOnly),
            TRACE_CONTROL_FLAG_TRACE_IN_BOTH_DIRECTIONS => Ok(TraceControlFlag::TraceInBothDirections),
            _ => Err(trace_control_flag),
        }
    }
}

impl From<TraceControlFlag> for u8 {
    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    fn from(trace_control_flag: TraceControlFlag) -> u8 {
        match trace_control_flag {
            TraceControlFlag::NoTraceRequested => TRACE_CONTROL_FLAG_NO_TRACE_REQUESTED,
            TraceControlFlag::TraceTowardSourceOnly => TRACE_CONTROL_FLAG_TRACE_TOWARD_SOURCE_ONLY,
            TraceControlFlag::TraceTowardDestinationOnly => TRACE_CONTROL_FLAG_TRACE_TOWARD_DESTINATION_ONLY,
            TraceControlFlag::TraceInBothDirections => TRACE_CONTROL_FLAG_TRACE_IN_BOTH_DIRECTIONS,
        }
    }
}
