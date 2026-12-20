use crate::service::licklider_transmission_protocol_service::green_part_segment_arrival_indication::GreenPartSegmentArrivalIndication;
use crate::service::licklider_transmission_protocol_service::initial_transmission_completion_indication::InitialTransmissionCompletionIndication;
use crate::service::licklider_transmission_protocol_service::reception_session_cancellation_indication::ReceptionSessionCancellationIndication;
use crate::service::licklider_transmission_protocol_service::reception_session_start_indication::ReceptionSessionStartIndication;
use crate::service::licklider_transmission_protocol_service::red_part_reception_indication::RedPartReceptionIndication;
use crate::service::licklider_transmission_protocol_service::transmission_session_cancellation_indication::TransmissionSessionCancellationIndication;
use crate::service::licklider_transmission_protocol_service::transmission_session_completion_indication::TransmissionSessionCompletionIndication;
use crate::service::licklider_transmission_protocol_service::transmission_session_start_indication::TransmissionSessionStartIndication;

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

/// CCSDS 734.1-B-1 - 4.4 LTP Service Primitives
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Indication<'a> {
    TransmissionSessionStartIndication(TransmissionSessionStartIndication),
    ReceptionSessionStartIndication(ReceptionSessionStartIndication),
    GreenPartSegmentArrivalIndication(GreenPartSegmentArrivalIndication<&'a [u8]>),
    RedPartReceptionIndication(RedPartReceptionIndication<&'a [u8]>),
    InitialTransmissionCompletionIndication(InitialTransmissionCompletionIndication),
    TransmissionSessionCompletionIndication(TransmissionSessionCompletionIndication),
    TransmissionSessionCancellationIndication(TransmissionSessionCancellationIndication),
    ReceptionSessionCancellationIndication(ReceptionSessionCancellationIndication),
}
