use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;

/// CCSDS 734.2-B-1 - 4.4.6 Poll.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PollRequest {
    pub destination_communications_endpoint_identifier: InterplanetaryNetworkEndpointIdentifier,
}

impl PollRequest {
    /// CCSDS 734.2-B-1 - 4.4.6 Poll.request
    pub fn new(destination_communications_endpoint_identifier: InterplanetaryNetworkEndpointIdentifier) -> Self {
        Self {
            destination_communications_endpoint_identifier,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
    use crate::service::bundle_protocol_service::poll_request::PollRequest;

    #[test]
    fn holds_its_parameters() {
        let endpoint_identifier = InterplanetaryNetworkEndpointIdentifier::new(1, 2).unwrap();

        assert_eq!(PollRequest::new(endpoint_identifier).destination_communications_endpoint_identifier, endpoint_identifier);
    }
}
