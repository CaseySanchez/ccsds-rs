use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use crate::service::bundle_protocol_service::DeliveryFailureAction;

/// CCSDS 734.2-B-1 - 4.4.1 Register.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisterRequest {
    pub delivery_failure_action: DeliveryFailureAction,
    pub destination_communications_endpoint_identifier: InterplanetaryNetworkEndpointIdentifier,
}

impl RegisterRequest {
    /// CCSDS 734.2-B-1 - 4.4.1 Register.request
    pub fn new(delivery_failure_action: DeliveryFailureAction, destination_communications_endpoint_identifier: InterplanetaryNetworkEndpointIdentifier) -> Self {
        Self {
            delivery_failure_action,
            destination_communications_endpoint_identifier,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
    use crate::service::bundle_protocol_service::DeliveryFailureAction;
    use crate::service::bundle_protocol_service::register_request::RegisterRequest;

    #[test]
    fn holds_its_parameters() {
        let endpoint_identifier = InterplanetaryNetworkEndpointIdentifier::new(1, 2).unwrap();
        let register_request = RegisterRequest::new(DeliveryFailureAction::Defer, endpoint_identifier);

        assert_eq!(register_request.delivery_failure_action, DeliveryFailureAction::Defer);
        assert_eq!(register_request.destination_communications_endpoint_identifier, endpoint_identifier);
    }
}
