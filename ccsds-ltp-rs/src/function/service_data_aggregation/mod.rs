use core::time::Duration;

use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

pub mod service_data_aggregation;

/// CCSDS 734.1-B-1 - 7.2.3.1 Client Service ID
pub const CLIENT_SERVICE_IDENTIFIER_SERVICE_DATA_AGGREGATION: u64 = 2;

/// CCSDS 734.1-B-1 - 7.2.3.5.1 Red-Part Reception
pub trait ClientDataUnitLength {
    /// CCSDS 734.1-B-1 - 7.2.3.5.1 Red-Part Reception
    fn client_data_unit_length(&self, client_service_identifier: u64, buffer: &[u8]) -> Option<usize>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceDataAggregationError {
    AggregationBufferPoolFull,
    AggregationBufferFull,
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}

/// CCSDS 734.1-B-1 - 7.2.3.5.2 Reception Cancellation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceAccessPoint {
    pub client_service_identifier: u64,
}

/// CCSDS 734.1-B-1 - 7.2.1 Discussion-LTP SDA Definitions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientDataCapsule<'a> {
    pub client_service_identifier: u64,
    pub client_data_unit: &'a [u8],
}

/// CCSDS 734.1-B-1 - 7.2.3.4.1 Transmission Initiation
#[derive(Debug)]
pub struct AggregationBuffer<'s> {
    pub buffer: &'s mut [u8],
    pub length: usize,
    pub remote_engine_identifier: Option<u64>,
    pub earliest_retention_time: Option<Duration>,
}

impl<'s> AggregationBuffer<'s> {
    /// CCSDS 734.1-B-1 - 7.2.3.4.1 Transmission Initiation
    pub fn new(buffer: &'s mut [u8]) -> Self {
        Self {
            buffer,
            length: 0,
            remote_engine_identifier: None,
            earliest_retention_time: None,
        }
    }

    /// CCSDS 734.1-B-1 - 7.2.1 Discussion-LTP SDA Definitions
    pub fn aggregated_service_data_unit(&self) -> &[u8] {
        &self.buffer[..self.length]
    }

    /// CCSDS 734.1-B-1 - 7.2.3.4.1.2 Size Limit Reached
    pub fn clear(&mut self) {
        self.length = 0;
        self.remote_engine_identifier = None;
        self.earliest_retention_time = None;
    }
}

/// CCSDS 734.1-B-1 - 7.2.3.5.1 Red-Part Reception
#[derive(Debug, Clone, Copy)]
pub struct ClientDataCapsules<'a, DataUnitLength> {
    pub client_data_unit_length: &'a DataUnitLength,
    pub aggregated_service_data_unit: &'a [u8],
    pub position: usize,
}

impl<'a, DataUnitLength: ClientDataUnitLength> Iterator for ClientDataCapsules<'a, DataUnitLength> {
    type Item = ClientDataCapsule<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let client_service_identifier_start = self.position;

        let remaining = match self.aggregated_service_data_unit.get(client_service_identifier_start..) {
            Some(remaining) if !remaining.is_empty() => remaining,
            _ => return None,
        };

        let (client_service_identifier, client_service_identifier_length) = match SelfDelimitingNumericValue::decode(remaining) {
            Ok(decoded) => decoded,
            Err(_) => return None,
        };

        let client_service_identifier_end = client_service_identifier_start + client_service_identifier_length;
        let client_data_unit_start = client_service_identifier_end;

        let client_data_unit_length = match self.client_data_unit_length.client_data_unit_length(client_service_identifier.value, &self.aggregated_service_data_unit[client_data_unit_start..]) {
            Some(client_data_unit_length) => client_data_unit_length,
            None => return None,
        };

        let client_data_unit_end = match client_data_unit_start.checked_add(client_data_unit_length) {
            Some(client_data_unit_end) => client_data_unit_end,
            None => return None,
        };

        let client_data_unit = match self.aggregated_service_data_unit.get(client_data_unit_start..client_data_unit_end) {
            Some(client_data_unit) => client_data_unit,
            None => return None,
        };

        self.position = client_data_unit_end;

        Some(ClientDataCapsule {
            client_service_identifier: client_service_identifier.value,
            client_data_unit,
        })
    }
}
