use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
use crate::service::service_data_aggregation_service::ServiceDataAggregationServiceError;

/// CCSDS 734.1-B-1 - 7.2.2 Service Interface
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceDataAggregationTransmissionRequest<ClientServiceData> {
    pub transmission_request: TransmissionRequest<ClientServiceData>,
}

impl<ClientServiceData: AsRef<[u8]>> ServiceDataAggregationTransmissionRequest<ClientServiceData> {
    /// CCSDS 734.1-B-1 - 7.2.2 Service Interface
    pub fn new(transmission_request: TransmissionRequest<ClientServiceData>) -> Result<Self, ServiceDataAggregationServiceError> {
        if transmission_request.length_of_the_red_part_of_the_data != transmission_request.client_service_data_to_send.as_ref().len() {
            return Err(ServiceDataAggregationServiceError::InvalidLengthOfTheRedPartOfTheData);
        }

        Ok(Self { transmission_request })
    }
}

#[cfg(test)]
mod test {
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
    use crate::service::service_data_aggregation_service::ServiceDataAggregationServiceError;
    use crate::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;

    #[test]
    fn accepts_only_fully_red_requests() {
        let data = [0u8; 4];

        assert!(ServiceDataAggregationTransmissionRequest::new(TransmissionRequest::new(1, 2, &data, 4).unwrap()).is_ok());
        assert_eq!(ServiceDataAggregationTransmissionRequest::new(TransmissionRequest::new(1, 2, &data, 3).unwrap()), Err(ServiceDataAggregationServiceError::InvalidLengthOfTheRedPartOfTheData));
    }
}
