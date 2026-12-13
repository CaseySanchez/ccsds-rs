use crate::service::bundle_protocol_service::LocalBundleIdentifier;

/// CCSDS 734.2-B-1 - 4.4.5 Cancel.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelRequest {
    pub local_bundle_identifier: LocalBundleIdentifier,
}

impl CancelRequest {
    /// CCSDS 734.2-B-1 - 4.4.5 Cancel.request
    pub fn new(local_bundle_identifier: LocalBundleIdentifier) -> Self {
        Self { local_bundle_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::service::bundle_protocol_service::cancel_request::CancelRequest;

    #[test]
    fn holds_its_parameters() {
        assert_eq!(CancelRequest::new(7).local_bundle_identifier, 7);
    }
}
