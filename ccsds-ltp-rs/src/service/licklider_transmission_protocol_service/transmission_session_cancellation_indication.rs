use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// CCSDS 734.1-B-1 - 4.4.10 TransmissionSessionCancellation.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransmissionSessionCancellationIndication {
    pub session_identifier: SessionIdentifier,
    pub reason_code: ReasonCode,
}

impl TransmissionSessionCancellationIndication {
    /// CCSDS 734.1-B-1 - 4.4.10 TransmissionSessionCancellation.indication
    pub fn new(session_identifier: SessionIdentifier, reason_code: ReasonCode) -> Self {
        Self { session_identifier, reason_code }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::service::licklider_transmission_protocol_service::transmission_session_cancellation_indication::TransmissionSessionCancellationIndication;

    #[test]
    fn holds_the_session_identifier_and_reason_code() {
        let indication = TransmissionSessionCancellationIndication::new(SessionIdentifier::new(0x4000, 1), ReasonCode::RetransmissionLimitExceeded);

        assert_eq!(indication.session_identifier, SessionIdentifier::new(0x4000, 1));
        assert_eq!(indication.reason_code, ReasonCode::RetransmissionLimitExceeded);
    }
}
