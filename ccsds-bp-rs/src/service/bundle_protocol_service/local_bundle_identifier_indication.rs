use crate::service::bundle_protocol_service::LocalBundleIdentifier;

/// CCSDS 734.2-B-1 - 4.4.7 LocalBundleID.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalBundleIdentifierIndication {
    pub local_bundle_identifier: LocalBundleIdentifier,
}

impl LocalBundleIdentifierIndication {
    /// CCSDS 734.2-B-1 - 4.4.7 LocalBundleID.indication
    pub fn new(local_bundle_identifier: LocalBundleIdentifier) -> Self {
        Self { local_bundle_identifier }
    }
}

#[cfg(test)]
mod test {
    use crate::service::bundle_protocol_service::local_bundle_identifier_indication::LocalBundleIdentifierIndication;

    #[test]
    fn holds_its_parameters() {
        assert_eq!(LocalBundleIdentifierIndication::new(7).local_bundle_identifier, 7);
    }
}
