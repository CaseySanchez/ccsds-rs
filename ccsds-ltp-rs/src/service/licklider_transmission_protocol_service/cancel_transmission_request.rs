use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// CCSDS 734.1-B-1 - 4.4.2 CancelTransmission.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelTransmissionRequest {
    pub session_identifier: SessionIdentifier,
}

impl CancelTransmissionRequest {
    /// CCSDS 734.1-B-1 - 4.4.2 CancelTransmission.request
    pub fn new(session_identifier: SessionIdentifier) -> Self {
        Self { session_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::service::licklider_transmission_protocol_service::cancel_transmission_request::CancelTransmissionRequest;

    #[test]
    fn holds_the_session_identifier() {
        assert_eq!(CancelTransmissionRequest::new(SessionIdentifier::new(0x4000, 1)).session_identifier, SessionIdentifier::new(0x4000, 1));
    }
}
