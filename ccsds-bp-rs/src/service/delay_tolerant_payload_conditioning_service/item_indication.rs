use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;

/// CCSDS 734.2-B-1 - E2.1.5.4 Item.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemIndication<'a, ApplicationDataItem> {
    pub application_data_item: ApplicationDataItem,
    pub topic_identifier: u64,
    pub source_endpoint_identifier: EndpointIdentifier<'a>,
}

impl<'a, ApplicationDataItem: AsRef<[u8]>> ItemIndication<'a, ApplicationDataItem> {
    /// CCSDS 734.2-B-1 - E2.1.5.4 Item.indication
    pub fn new(application_data_item: ApplicationDataItem, topic_identifier: u64, source_endpoint_identifier: EndpointIdentifier<'a>) -> Self {
        Self {
            application_data_item,
            topic_identifier,
            source_endpoint_identifier,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::service::delay_tolerant_payload_conditioning_service::item_indication::ItemIndication;

    #[test]
    fn creates_an_item_indication() {
        let source_endpoint_identifier = EndpointIdentifier::new(b"ipn", b"1.1").unwrap();
        let item_indication = ItemIndication::new(b"item", 7, source_endpoint_identifier);

        assert_eq!(item_indication.application_data_item, b"item");
        assert_eq!(item_indication.topic_identifier, 7);
        assert_eq!(item_indication.source_endpoint_identifier, source_endpoint_identifier);
    }
}
