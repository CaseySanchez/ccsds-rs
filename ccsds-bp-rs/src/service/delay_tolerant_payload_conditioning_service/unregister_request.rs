/// CCSDS 734.2-B-1 - E2.1.5.2 Unregister.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnregisterRequest {
    pub topic_identifier: u64,
}

impl UnregisterRequest {
    /// CCSDS 734.2-B-1 - E2.1.5.2 Unregister.request
    pub fn new(topic_identifier: u64) -> Self {
        Self { topic_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::service::delay_tolerant_payload_conditioning_service::unregister_request::UnregisterRequest;

    #[test]
    fn creates_an_unregister_request() {
        assert_eq!(UnregisterRequest::new(2).topic_identifier, 2);
    }
}
