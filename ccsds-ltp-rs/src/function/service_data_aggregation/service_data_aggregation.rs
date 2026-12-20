use core::time::Duration;

use crate::function::management_information_base::ManagementInformationBase;
use crate::function::service_data_aggregation::AggregationBuffer;
use crate::function::service_data_aggregation::ClientDataCapsules;
use crate::function::service_data_aggregation::ClientDataUnitLength;
use crate::function::service_data_aggregation::ServiceDataAggregationError;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;
use crate::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;

/// CCSDS 734.1-B-1 - 7.2 LTP SDA Specification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServiceDataAggregation;

impl ServiceDataAggregation {
    /// CCSDS 734.1-B-1 - 7.2 LTP SDA Specification
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.1-B-1 - 7.2.3.4.1 Transmission Initiation
    pub fn retain<Mib: ManagementInformationBase, ClientServiceData: AsRef<[u8]>>(
        &self,
        management_information_base: &Mib,
        aggregation_buffers: &mut [AggregationBuffer<'_>],
        service_data_aggregation_transmission_request: &ServiceDataAggregationTransmissionRequest<ClientServiceData>,
        now: Duration,
    ) -> Result<Option<usize>, ServiceDataAggregationError> {
        let transmission_request = &service_data_aggregation_transmission_request.transmission_request;
        let remote_engine_identifier = transmission_request.destination_ltp_engine_identifier;

        let aggregation_buffer_index = match aggregation_buffers.iter().position(|aggregation_buffer| aggregation_buffer.remote_engine_identifier == Some(remote_engine_identifier)) {
            Some(aggregation_buffer_index) => aggregation_buffer_index,
            None => match aggregation_buffers.iter().position(|aggregation_buffer| aggregation_buffer.remote_engine_identifier.is_none()) {
                Some(aggregation_buffer_index) => aggregation_buffer_index,
                None => return Err(ServiceDataAggregationError::AggregationBufferPoolFull),
            },
        };

        let aggregation_buffer = &mut aggregation_buffers[aggregation_buffer_index];
        let client_service_identifier = SelfDelimitingNumericValue::new(transmission_request.destination_client_service_identifier);
        let client_service_identifier_start = aggregation_buffer.length;
        let client_service_identifier_end = client_service_identifier_start + client_service_identifier.encoded_length();
        let client_data_unit_start = client_service_identifier_end;
        let client_data_unit_end = client_data_unit_start + transmission_request.client_service_data_to_send.as_ref().len();

        if aggregation_buffer.buffer.len() < client_data_unit_end {
            return Err(ServiceDataAggregationError::AggregationBufferFull);
        }

        if let Err(error) = client_service_identifier.encode(&mut aggregation_buffer.buffer[client_service_identifier_start..client_service_identifier_end]) {
            return Err(ServiceDataAggregationError::SelfDelimitingNumericValueError(error));
        }

        aggregation_buffer.buffer[client_data_unit_start..client_data_unit_end].copy_from_slice(transmission_request.client_service_data_to_send.as_ref());
        aggregation_buffer.length = client_data_unit_end;
        aggregation_buffer.remote_engine_identifier = Some(remote_engine_identifier);

        if aggregation_buffer.earliest_retention_time.is_none() {
            aggregation_buffer.earliest_retention_time = Some(now);
        }

        if aggregation_buffer.length >= management_information_base.local_engine_configuration_information().service_data_aggregation_aggregation_size {
            return Ok(Some(aggregation_buffer_index));
        }

        Ok(None)
    }

    /// CCSDS 734.1-B-1 - 7.2.3.4.1.3 Time Limit Reached
    pub fn expire<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, aggregation_buffers: &[AggregationBuffer<'_>], now: Duration) -> Option<usize> {
        let service_data_aggregation_aggregation_time = management_information_base.local_engine_configuration_information().service_data_aggregation_aggregation_time;

        aggregation_buffers.iter().position(|aggregation_buffer| aggregation_buffer.earliest_retention_time.is_some_and(|earliest_retention_time| now.saturating_sub(earliest_retention_time) > service_data_aggregation_aggregation_time))
    }

    /// CCSDS 734.1-B-1 - 7.2.3.4.1.3 Time Limit Reached
    pub fn next_expiration<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, aggregation_buffers: &[AggregationBuffer<'_>]) -> Option<Duration> {
        let service_data_aggregation_aggregation_time = management_information_base.local_engine_configuration_information().service_data_aggregation_aggregation_time;

        aggregation_buffers
            .iter()
            .filter_map(|aggregation_buffer| aggregation_buffer.earliest_retention_time)
            .filter_map(|earliest_retention_time| earliest_retention_time.checked_add(service_data_aggregation_aggregation_time))
            .filter_map(|time_limit| time_limit.checked_add(Duration::from_nanos(1)))
            .min()
    }

    /// CCSDS 734.1-B-1 - 7.2.3.5.1 Red-Part Reception
    pub fn extract<'a, DataUnitLength: ClientDataUnitLength>(&self, client_data_unit_length: &'a DataUnitLength, aggregated_service_data_unit: &'a [u8]) -> ClientDataCapsules<'a, DataUnitLength> {
        ClientDataCapsules {
            client_data_unit_length,
            aggregated_service_data_unit,
            position: 0,
        }
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::service_data_aggregation::AggregationBuffer;
    use crate::function::service_data_aggregation::ClientDataCapsule;
    use crate::function::service_data_aggregation::ServiceDataAggregationError;
    use crate::function::service_data_aggregation::service_data_aggregation::ServiceDataAggregation;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::TestClientDataUnitLength;
    use crate::function::test::TestManagementInformationBase;
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
    use crate::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;

    fn request(client_service_identifier: u64, remote_engine_identifier: u64, data: &[u8]) -> ServiceDataAggregationTransmissionRequest<&[u8]> {
        ServiceDataAggregationTransmissionRequest::new(TransmissionRequest::new(client_service_identifier, remote_engine_identifier, data, data.len()).unwrap()).unwrap()
    }

    #[test]
    fn retains_capsules_until_the_size_threshold_is_reached() {
        let mut management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut buffers = [[0u8; 16]; 2];
        let [buffer_1, buffer_2] = &mut buffers;
        let mut aggregation_buffers = [AggregationBuffer::new(buffer_1), AggregationBuffer::new(buffer_2)];
        let service_data_aggregation = ServiceDataAggregation::new();

        management_information_base.service_data_aggregation_aggregation_size = 8;

        assert_eq!(service_data_aggregation.retain(&management_information_base, &mut aggregation_buffers, &request(1, REMOTE_ENGINE_IDENTIFIER, &[3, 0xA, 0xB]), Duration::from_secs(1)), Ok(None));
        assert_eq!(service_data_aggregation.retain(&management_information_base, &mut aggregation_buffers, &request(1, 3, &[1, 0xC]), Duration::from_secs(2)), Ok(None));
        assert_eq!(service_data_aggregation.retain(&management_information_base, &mut aggregation_buffers, &request(4, REMOTE_ENGINE_IDENTIFIER, &[2, 0xD, 0xE, 0xF]), Duration::from_secs(3)), Ok(Some(0)));
        assert_eq!(aggregation_buffers[0].aggregated_service_data_unit(), [1, 3, 0xA, 0xB, 4, 2, 0xD, 0xE, 0xF]);
        assert_eq!(aggregation_buffers[0].earliest_retention_time, Some(Duration::from_secs(1)));
        assert_eq!(service_data_aggregation.retain(&management_information_base, &mut aggregation_buffers, &request(1, 4, &[0]), Duration::from_secs(4)), Err(ServiceDataAggregationError::AggregationBufferPoolFull));
        assert_eq!(service_data_aggregation.retain(&management_information_base, &mut aggregation_buffers, &request(1, 3, &[0; 16]), Duration::from_secs(4)), Err(ServiceDataAggregationError::AggregationBufferFull));

        aggregation_buffers[0].clear();

        assert_eq!(aggregation_buffers[0].remote_engine_identifier, None);
    }

    #[test]
    fn expires_capsules_retained_longer_than_the_time_threshold() {
        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut buffer = [0u8; 16];
        let mut aggregation_buffers = [AggregationBuffer::new(&mut buffer)];
        let service_data_aggregation = ServiceDataAggregation::new();

        assert_eq!(service_data_aggregation.retain(&management_information_base, &mut aggregation_buffers, &request(1, REMOTE_ENGINE_IDENTIFIER, &[1, 0xA]), Duration::from_secs(5)), Ok(None));
        assert_eq!(service_data_aggregation.expire(&management_information_base, &aggregation_buffers, Duration::from_secs(6)), None);
        assert_eq!(service_data_aggregation.expire(&management_information_base, &aggregation_buffers, Duration::from_millis(6001)), Some(0));
    }

    #[test]
    fn reports_the_next_expiration_after_the_time_threshold() {
        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let mut buffer_1 = [0u8; 16];
        let mut buffer_2 = [0u8; 16];
        let mut aggregation_buffers = [AggregationBuffer::new(&mut buffer_1), AggregationBuffer::new(&mut buffer_2)];
        let service_data_aggregation = ServiceDataAggregation::new();

        assert_eq!(service_data_aggregation.next_expiration(&management_information_base, &aggregation_buffers), None);
        assert_eq!(service_data_aggregation.retain(&management_information_base, &mut aggregation_buffers, &request(1, REMOTE_ENGINE_IDENTIFIER, &[1, 0xA]), Duration::from_secs(5)), Ok(None));

        let next_expiration = service_data_aggregation.next_expiration(&management_information_base, &aggregation_buffers);

        assert_eq!(next_expiration, Some(Duration::from_secs(6) + Duration::from_nanos(1)));
        assert_eq!(service_data_aggregation.expire(&management_information_base, &aggregation_buffers, Duration::from_secs(6)), None);
        assert_eq!(service_data_aggregation.expire(&management_information_base, &aggregation_buffers, Duration::from_secs(6) + Duration::from_nanos(1)), Some(0));
    }

    #[test]
    fn extracts_capsules_until_a_length_cannot_be_determined() {
        let service_data_aggregation = ServiceDataAggregation::new();
        let aggregated_service_data_unit = [1, 2, 0xA, 0xB, 4, 1, 0xC, 1, 5, 0xD];
        let mut capsules = service_data_aggregation.extract(&TestClientDataUnitLength, &aggregated_service_data_unit);

        assert_eq!(capsules.next(), Some(ClientDataCapsule { client_service_identifier: 1, client_data_unit: &[2, 0xA, 0xB] }));
        assert_eq!(capsules.next(), Some(ClientDataCapsule { client_service_identifier: 4, client_data_unit: &[1, 0xC] }));
        assert_eq!(capsules.next(), None);
    }
}
