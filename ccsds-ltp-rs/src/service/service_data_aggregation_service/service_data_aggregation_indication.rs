use crate::function::service_data_aggregation::ServiceAccessPoint;

/// CCSDS 734.1-B-1 - 7.2.2 Service Interface
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceDataAggregationIndication<Indication> {
    pub service_access_point: ServiceAccessPoint,
    pub indication: Indication,
}

impl<Indication> ServiceDataAggregationIndication<Indication> {
    /// CCSDS 734.1-B-1 - 7.2.2 Service Interface
    pub fn new(service_access_point: ServiceAccessPoint, indication: Indication) -> Self {
        Self { service_access_point, indication }
    }
}

#[cfg(test)]
mod test {
    use crate::function::service_data_aggregation::ServiceAccessPoint;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::service::licklider_transmission_protocol_service::transmission_session_completion_indication::TransmissionSessionCompletionIndication;
    use crate::service::service_data_aggregation_service::service_data_aggregation_indication::ServiceDataAggregationIndication;

    #[test]
    fn carries_the_service_access_point_and_indication() {
        let service_access_point = ServiceAccessPoint { client_service_identifier: 1 };
        let indication = TransmissionSessionCompletionIndication::new(SessionIdentifier::new(1, 1));
        let service_data_aggregation_indication = ServiceDataAggregationIndication::new(service_access_point, indication);

        assert_eq!(service_data_aggregation_indication.service_access_point, service_access_point);
        assert_eq!(service_data_aggregation_indication.indication, indication);
    }
}
