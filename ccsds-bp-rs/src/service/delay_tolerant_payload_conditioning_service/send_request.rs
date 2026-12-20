use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;

/// CCSDS 734.2-B-1 - E2.1.5.3 Send.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendRequest<'a, ApplicationDataItem> {
    pub application_data_item: ApplicationDataItem,
    pub topic_identifier: u64,
    pub destination_endpoint_identifier: EndpointIdentifier<'a>,
    pub profile_identifier: u64,
}

impl<'a, ApplicationDataItem: AsRef<[u8]>> SendRequest<'a, ApplicationDataItem> {
    /// CCSDS 734.2-B-1 - E2.1.5.3 Send.request
    pub fn new(application_data_item: ApplicationDataItem, topic_identifier: u64, destination_endpoint_identifier: EndpointIdentifier<'a>, profile_identifier: u64) -> Self {
        Self {
            application_data_item,
            topic_identifier,
            destination_endpoint_identifier,
            profile_identifier,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;

    #[test]
    fn creates_a_send_request() {
        let destination_endpoint_identifier = EndpointIdentifier::new(b"ipn", b"2.1").unwrap();
        let send_request = SendRequest::new(b"item", 7, destination_endpoint_identifier, 3);

        assert_eq!(send_request.application_data_item, b"item");
        assert_eq!(send_request.topic_identifier, 7);
        assert_eq!(send_request.destination_endpoint_identifier, destination_endpoint_identifier);
        assert_eq!(send_request.profile_identifier, 3);
    }
}
