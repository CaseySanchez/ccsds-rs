pub mod cancel_reception_request;
pub mod cancel_transmission_request;
pub mod green_part_segment_arrival_indication;
pub mod initial_transmission_completion_indication;
pub mod reception_session_cancellation_indication;
pub mod reception_session_start_indication;
pub mod red_part_reception_indication;
pub mod transmission_request;
pub mod transmission_session_cancellation_indication;
pub mod transmission_session_completion_indication;
pub mod transmission_session_start_indication;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LickliderTransmissionProtocolServiceError {
    InvalidLengthOfTheRedPartOfTheData,
}
