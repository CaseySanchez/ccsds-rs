use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::service::bundle_protocol_service::BundleProtocolServiceError;
use crate::service::bundle_protocol_service::ClassOfService;
use crate::service::bundle_protocol_service::DeliveryOptions;

/// CCSDS 734.2-B-1 - 4.4.4 Send.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendRequest<'a, ApplicationDataUnit> {
    pub source_communications_endpoint_identifier: EndpointIdentifier<'a>,
    pub destination_communications_endpoint_identifier: EndpointIdentifier<'a>,
    pub report_to_communications_endpoint_identifier: EndpointIdentifier<'a>,
    pub class_of_service: ClassOfService,
    pub is_singleton_endpoint_identifier: bool,
    pub delivery_options: DeliveryOptions,
    pub lifetime: u64,
    pub application_data_unit: ApplicationDataUnit,
}

impl<'a, ApplicationDataUnit: AsRef<[u8]>> SendRequest<'a, ApplicationDataUnit> {
    /// CCSDS 734.2-B-1 - 4.4.4 Send.request
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        source_communications_endpoint_identifier: EndpointIdentifier<'a>,
        destination_communications_endpoint_identifier: EndpointIdentifier<'a>,
        report_to_communications_endpoint_identifier: EndpointIdentifier<'a>,
        class_of_service: ClassOfService,
        is_singleton_endpoint_identifier: bool,
        delivery_options: DeliveryOptions,
        lifetime: u64,
        application_data_unit: ApplicationDataUnit,
    ) -> Result<Self, BundleProtocolServiceError> {
        if let Some(extended_class_of_service) = delivery_options.extended_class_of_service
            && let Err(error) = extended_class_of_service.validate()
        {
            return Err(BundleProtocolServiceError::ExtendedClassOfServiceBlockError(error));
        }

        Ok(Self {
            source_communications_endpoint_identifier,
            destination_communications_endpoint_identifier,
            report_to_communications_endpoint_identifier,
            class_of_service,
            is_singleton_endpoint_identifier,
            delivery_options,
            lifetime,
            application_data_unit,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::extended_class_of_service_block::ExtendedClassOfServiceBlockError;
    use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
    use crate::service::bundle_protocol_service::BundleProtocolServiceError;
    use crate::service::bundle_protocol_service::ClassOfService;
    use crate::service::bundle_protocol_service::DeliveryOptions;
    use crate::service::bundle_protocol_service::send_request::SendRequest;

    fn send_request(extended_class_of_service: Option<ExtendedClassOfServiceBlock>) -> Result<SendRequest<'static, &'static [u8]>, BundleProtocolServiceError> {
        let delivery_options = DeliveryOptions {
            extended_class_of_service,
            ..DeliveryOptions::default()
        };

        SendRequest::new(
            EndpointIdentifier::new(b"ipn", b"1.1").unwrap(),
            EndpointIdentifier::new(b"ipn", b"2.1").unwrap(),
            EndpointIdentifier::null(),
            ClassOfService::Normal,
            true,
            delivery_options,
            60,
            b"data",
        )
    }

    #[test]
    fn accepts_a_valid_extended_class_of_service() {
        assert!(send_request(None).is_ok());
        assert!(send_request(Some(ExtendedClassOfServiceBlock::new(false, false, true, 3, Some(9)))).is_ok());
    }

    #[test]
    fn rejects_an_invalid_extended_class_of_service() {
        let extended_class_of_service = ExtendedClassOfServiceBlock {
            flags: 0x04,
            ordinal: 0,
            flow_label: None,
        };

        assert_eq!(
            send_request(Some(extended_class_of_service)),
            Err(BundleProtocolServiceError::ExtendedClassOfServiceBlockError(ExtendedClassOfServiceBlockError::InconsistentFlowLabel))
        );
    }
}
