use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use crate::service::bundle_protocol_service::RegistrationState;

/// CCSDS 734.2-B-1 - 4.4.3 ChangeRegistrationState.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChangeRegistrationStateRequest {
    pub destination_communications_endpoint_identifier: InterplanetaryNetworkEndpointIdentifier,
    pub registration_state: RegistrationState,
}

impl ChangeRegistrationStateRequest {
    /// CCSDS 734.2-B-1 - 4.4.3 ChangeRegistrationState.request
    pub fn new(destination_communications_endpoint_identifier: InterplanetaryNetworkEndpointIdentifier, registration_state: RegistrationState) -> Self {
        Self {
            destination_communications_endpoint_identifier,
            registration_state,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
    use crate::service::bundle_protocol_service::RegistrationState;
    use crate::service::bundle_protocol_service::change_registration_state_request::ChangeRegistrationStateRequest;

    #[test]
    fn holds_its_parameters() {
        let endpoint_identifier = InterplanetaryNetworkEndpointIdentifier::new(1, 2).unwrap();
        let change_registration_state_request = ChangeRegistrationStateRequest::new(endpoint_identifier, RegistrationState::Active);

        assert_eq!(change_registration_state_request.destination_communications_endpoint_identifier, endpoint_identifier);
        assert_eq!(change_registration_state_request.registration_state, RegistrationState::Active);
    }
}
