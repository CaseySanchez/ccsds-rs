use crate::service::bundle_protocol_service::HeaderInformation;

/// CCSDS 734.2-B-1 - 4.4.8 BundleDelivery.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BundleDeliveryIndication<'a, ApplicationDataUnit> {
    pub header_information: HeaderInformation<'a>,
    pub application_data_unit: ApplicationDataUnit,
}

impl<'a, ApplicationDataUnit: AsRef<[u8]>> BundleDeliveryIndication<'a, ApplicationDataUnit> {
    /// CCSDS 734.2-B-1 - 4.4.8 BundleDelivery.indication
    pub fn new(header_information: HeaderInformation<'a>, application_data_unit: ApplicationDataUnit) -> Self {
        Self {
            header_information,
            application_data_unit,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
    use crate::service::bundle_protocol_service::HeaderInformation;
    use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;

    #[test]
    fn holds_its_parameters() {
        let header_information = HeaderInformation {
            source_endpoint_identifier: EndpointIdentifier::null(),
            destination_endpoint_identifier: EndpointIdentifier::new(b"ipn", b"1.1").unwrap(),
            creation_timestamp: CreationTimestamp::new(1, 0),
            remaining_time_to_live: 10,
            time_of_delivery: DelayTolerantNetworkingTime::new(2, 0).unwrap(),
            application_data_unit_is_an_administrative_record: false,
            acknowledgement_by_application_is_requested: true,
        };

        let bundle_delivery_indication = BundleDeliveryIndication::new(header_information, b"data");

        assert_eq!(bundle_delivery_indication.header_information, header_information);
        assert_eq!(bundle_delivery_indication.application_data_unit, b"data");
    }
}
