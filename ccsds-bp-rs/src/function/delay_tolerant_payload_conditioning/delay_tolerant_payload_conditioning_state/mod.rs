pub mod delay_tolerant_payload_conditioning_state;

use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;

/// CCSDS 734.2-B-1 - E3.3.4 Payload Aggregation
pub const APPLICATION_DATA_ITEM_RECORD_HEADER_LENGTH: usize = 16;

/// CCSDS 734.2-B-1 - E1.3.8 Topic Registration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopicRegistration {
    pub topic_identifier: u64,
    pub user_application: u64,
    pub elision_function: Option<u64>,
}

/// CCSDS 734.2-B-1 - E1.3.10 Payload Aggregator
#[derive(Debug, PartialEq, Eq)]
pub struct PayloadAggregator<'a> {
    pub destination_endpoint_identifier_buffer: &'a mut [u8],
    pub destination_endpoint_identifier_length: usize,
    pub profile_index: usize,
    pub payload_counter: u64,
    pub aggregation_deadline: u64,
    pub payload_buffer: &'a mut [u8],
    pub payload_length: usize,
    pub in_use: bool,
}

impl<'a> PayloadAggregator<'a> {
    /// CCSDS 734.2-B-1 - E1.3.10 Payload Aggregator
    pub fn new(destination_endpoint_identifier_buffer: &'a mut [u8], payload_buffer: &'a mut [u8]) -> Self {
        Self {
            destination_endpoint_identifier_buffer,
            destination_endpoint_identifier_length: 0,
            profile_index: 0,
            payload_counter: 0,
            aggregation_deadline: 0,
            payload_buffer,
            payload_length: 0,
            in_use: false,
        }
    }

    /// CCSDS 734.2-B-1 - E1.3.10 Payload Aggregator
    pub fn destination_endpoint_identifier(&self) -> Option<EndpointIdentifier<'_>> {
        EndpointIdentifier::decode(&self.destination_endpoint_identifier_buffer[..self.destination_endpoint_identifier_length]).ok()
    }

    /// CCSDS 734.2-B-1 - E3.3.6 Payload Size Limit Check
    pub fn payload_size(&self) -> u64 {
        ApplicationDataItemRecords::new(&self.payload_buffer[..self.payload_length]).map(|record| record.application_data_item.len() as u64).sum()
    }
}

/// CCSDS 734.2-B-1 - E3.4 Payload Completion
#[derive(Debug, PartialEq, Eq)]
pub struct OutboundDataProtocolDataUnit<'a> {
    pub buffer: &'a mut [u8],
    pub length: usize,
    pub payload_aggregator_index: usize,
    pub payload_sequence_number: u64,
    pub transmission_count: u64,
    pub acknowledgment_deadline: u64,
    pub in_use: bool,
}

impl<'a> OutboundDataProtocolDataUnit<'a> {
    /// CCSDS 734.2-B-1 - E3.4 Payload Completion
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self {
            buffer,
            length: 0,
            payload_aggregator_index: 0,
            payload_sequence_number: 0,
            transmission_count: 0,
            acknowledgment_deadline: 0,
            in_use: false,
        }
    }
}

/// CCSDS 734.2-B-1 - E1.3.11 Data PDU Collector
#[derive(Debug, PartialEq, Eq)]
pub struct DataProtocolDataUnitCollector<'a> {
    pub source_endpoint_identifier_buffer: &'a mut [u8],
    pub source_endpoint_identifier_length: usize,
    pub profile_identifier: u64,
    pub payload_counter: u64,
    pub in_use: bool,
}

impl<'a> DataProtocolDataUnitCollector<'a> {
    /// CCSDS 734.2-B-1 - E1.3.11 Data PDU Collector
    pub fn new(source_endpoint_identifier_buffer: &'a mut [u8]) -> Self {
        Self {
            source_endpoint_identifier_buffer,
            source_endpoint_identifier_length: 0,
            profile_identifier: 0,
            payload_counter: 0,
            in_use: false,
        }
    }

    /// CCSDS 734.2-B-1 - E1.3.11 Data PDU Collector
    pub fn source_endpoint_identifier(&self) -> Option<EndpointIdentifier<'_>> {
        EndpointIdentifier::decode(&self.source_endpoint_identifier_buffer[..self.source_endpoint_identifier_length]).ok()
    }
}

/// CCSDS 734.2-B-1 - E3.10.4 Payload Collection
#[derive(Debug, PartialEq, Eq)]
pub struct ReceivedDataProtocolDataUnit<'a> {
    pub buffer: &'a mut [u8],
    pub length: usize,
    pub collector_index: usize,
    pub payload_sequence_number: u64,
    pub placeholder_expiration_time: Option<u64>,
    pub in_use: bool,
}

impl<'a> ReceivedDataProtocolDataUnit<'a> {
    /// CCSDS 734.2-B-1 - E3.10.4 Payload Collection
    pub fn new(buffer: &'a mut [u8]) -> Self {
        Self {
            buffer,
            length: 0,
            collector_index: 0,
            payload_sequence_number: 0,
            placeholder_expiration_time: None,
            in_use: false,
        }
    }
}

/// CCSDS 734.2-B-1 - E3.3.4 Payload Aggregation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplicationDataItemRecord<'a> {
    pub record_start: usize,
    pub record_end: usize,
    pub topic_identifier: u64,
    pub application_data_item: &'a [u8],
}

/// CCSDS 734.2-B-1 - E3.3.4 Payload Aggregation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplicationDataItemRecords<'a> {
    pub buffer: &'a [u8],
    pub position: usize,
}

impl<'a> ApplicationDataItemRecords<'a> {
    /// CCSDS 734.2-B-1 - E3.3.4 Payload Aggregation
    pub fn new(buffer: &'a [u8]) -> Self {
        Self { buffer, position: 0 }
    }

    /// CCSDS 734.2-B-1 - E3.3.4 Payload Aggregation
    pub fn encode(topic_identifier: u64, application_data_item: &[u8], buffer: &mut [u8]) -> Option<usize> {
        let topic_identifier_start = 0;
        let topic_identifier_end = topic_identifier_start + 8;
        let application_data_item_length_start = topic_identifier_end;
        let application_data_item_length_end = application_data_item_length_start + 8;
        let application_data_item_start = application_data_item_length_end;
        let application_data_item_end = application_data_item_start + application_data_item.len();

        if application_data_item_end > buffer.len() {
            return None;
        }

        let application_data_item_length = application_data_item.len() as u64;

        buffer[topic_identifier_start..topic_identifier_end].copy_from_slice(&topic_identifier.to_be_bytes());
        buffer[application_data_item_length_start..application_data_item_length_end].copy_from_slice(&application_data_item_length.to_be_bytes());
        buffer[application_data_item_start..application_data_item_end].copy_from_slice(application_data_item);

        Some(application_data_item_end)
    }
}

impl<'a> Iterator for ApplicationDataItemRecords<'a> {
    type Item = ApplicationDataItemRecord<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let record_start = self.position;
        let topic_identifier_start = record_start;
        let topic_identifier_end = topic_identifier_start + 8;
        let application_data_item_length_start = topic_identifier_end;
        let application_data_item_length_end = application_data_item_length_start + 8;

        if application_data_item_length_end > self.buffer.len() {
            return None;
        }

        let mut topic_identifier = 0u64;
        let mut application_data_item_length = 0u64;

        for octet in &self.buffer[topic_identifier_start..topic_identifier_end] {
            topic_identifier = (topic_identifier << 8) | *octet as u64;
        }

        for octet in &self.buffer[application_data_item_length_start..application_data_item_length_end] {
            application_data_item_length = (application_data_item_length << 8) | *octet as u64;
        }

        let application_data_item_start = application_data_item_length_end;

        let application_data_item_end = match usize::try_from(application_data_item_length) {
            Ok(length) => application_data_item_start + length,
            Err(_) => return None,
        };

        if application_data_item_end > self.buffer.len() {
            return None;
        }

        self.position = application_data_item_end;

        Some(ApplicationDataItemRecord {
            record_start,
            record_end: application_data_item_end,
            topic_identifier,
            application_data_item: &self.buffer[application_data_item_start..application_data_item_end],
        })
    }
}

/// CCSDS 734.2-B-1 - E3.3.5 Elision
#[derive(Debug, PartialEq, Eq)]
pub struct ApplicationDataItemList<'a> {
    pub topic_identifier: u64,
    pub payload_buffer: &'a mut [u8],
    pub payload_length: usize,
}

impl<'a> ApplicationDataItemList<'a> {
    /// CCSDS 734.2-B-1 - E3.3.5 Elision
    pub fn new(topic_identifier: u64, payload_buffer: &'a mut [u8], payload_length: usize) -> Self {
        Self {
            topic_identifier,
            payload_buffer,
            payload_length,
        }
    }

    fn record(&self, index: usize) -> Option<ApplicationDataItemRecord<'_>> {
        ApplicationDataItemRecords::new(&self.payload_buffer[..self.payload_length]).filter(|record| record.topic_identifier == self.topic_identifier).nth(index)
    }

    /// CCSDS 734.2-B-1 - E3.3.5 Elision
    pub fn len(&self) -> usize {
        ApplicationDataItemRecords::new(&self.payload_buffer[..self.payload_length]).filter(|record| record.topic_identifier == self.topic_identifier).count()
    }

    /// CCSDS 734.2-B-1 - E3.3.5 Elision
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// CCSDS 734.2-B-1 - E3.3.5 Elision
    pub fn get(&self, index: usize) -> Option<&[u8]> {
        match self.record(index) {
            Some(record) => Some(record.application_data_item),
            None => None,
        }
    }

    /// CCSDS 734.2-B-1 - E3.3.5 Elision
    pub fn remove(&mut self, index: usize) -> bool {
        let (record_start, record_end) = match self.record(index) {
            Some(record) => (record.record_start, record.record_end),
            None => return false,
        };

        self.payload_buffer.copy_within(record_end..self.payload_length, record_start);
        self.payload_length -= record_end - record_start;

        true
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ApplicationDataItemList;
    use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ApplicationDataItemRecords;
    use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::PayloadAggregator;

    fn payload(buffer: &mut [u8]) -> usize {
        let mut payload_length = 0;

        payload_length += ApplicationDataItemRecords::encode(1, b"a", &mut buffer[payload_length..]).unwrap();
        payload_length += ApplicationDataItemRecords::encode(2, b"bb", &mut buffer[payload_length..]).unwrap();
        payload_length += ApplicationDataItemRecords::encode(1, b"ccc", &mut buffer[payload_length..]).unwrap();

        payload_length
    }

    #[test]
    fn encodes_and_iterates_application_data_item_records() {
        let mut buffer = [0u8; 128];
        let payload_length = payload(&mut buffer);
        let mut records = ApplicationDataItemRecords::new(&buffer[..payload_length]);

        assert_eq!(records.next().unwrap().application_data_item, b"a");
        assert_eq!(records.next().unwrap().topic_identifier, 2);
        assert_eq!(records.next().unwrap().application_data_item, b"ccc");
        assert_eq!(records.next(), None);
        assert_eq!(ApplicationDataItemRecords::encode(1, b"a", &mut buffer[..16]), None);
    }

    #[test]
    fn lists_and_removes_application_data_items_of_one_topic() {
        let mut buffer = [0u8; 128];
        let payload_length = payload(&mut buffer);
        let mut application_data_items = ApplicationDataItemList::new(1, &mut buffer, payload_length);

        assert_eq!(application_data_items.len(), 2);
        assert_eq!(application_data_items.get(1), Some(&b"ccc"[..]));
        assert!(application_data_items.remove(0));
        assert!(!application_data_items.remove(1));
        assert_eq!(application_data_items.len(), 1);
        assert_eq!(application_data_items.get(0), Some(&b"ccc"[..]));
        assert!(!application_data_items.is_empty());

        let payload_length = application_data_items.payload_length;
        let mut records = ApplicationDataItemRecords::new(&buffer[..payload_length]);

        assert_eq!(records.next().unwrap().application_data_item, b"bb");
        assert_eq!(records.next().unwrap().application_data_item, b"ccc");
    }

    #[test]
    fn computes_the_payload_size() {
        let mut destination_buffer = [0u8; 16];
        let mut payload_buffer = [0u8; 128];
        let payload_length = payload(&mut payload_buffer);
        let mut payload_aggregator = PayloadAggregator::new(&mut destination_buffer, &mut payload_buffer);

        payload_aggregator.payload_length = payload_length;

        assert_eq!(payload_aggregator.payload_size(), 6);
    }
}
