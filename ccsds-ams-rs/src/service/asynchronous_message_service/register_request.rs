pub use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
pub use crate::service::asynchronous_message_service::DeliveryPointSpecification;

use crate::service::asynchronous_message_service::validate_delivery_specification;

/// CCSDS 735.1-B-1 - 3.1.3 REGISTER.REQUEST
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisterRequest<'a> {
    pub application_name: &'a [u8],
    pub authority_name: &'a [u8],
    pub unit_number: u16,
    pub role_number: u8,
    pub meta_ams_delivery_point_specification: Option<&'a [u8]>,
    pub delivery_specification: Option<&'a [DeliveryPointSpecification<'a>]>,
}

impl<'a> RegisterRequest<'a> {
    /// CCSDS 735.1-B-1 - 3.1.3.2 Semantics
    pub fn new(application_name: &'a [u8], authority_name: &'a [u8], unit_number: u16, role_number: u8, meta_ams_delivery_point_specification: Option<&'a [u8]>, delivery_specification: Option<&'a [DeliveryPointSpecification<'a>]>) -> Result<Self, AsynchronousMessageServiceError> {
        if let Err(asynchronous_message_service_error) = validate_delivery_specification(delivery_specification) {
            return Err(asynchronous_message_service_error);
        }

        Ok(Self {
            application_name,
            authority_name,
            unit_number,
            role_number,
            meta_ams_delivery_point_specification,
            delivery_specification,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
    use crate::service::asynchronous_message_service::DeliveryPointSpecification;
    use crate::service::asynchronous_message_service::register_request::RegisterRequest;

    const DELIVERY_SPECIFICATION: [DeliveryPointSpecification<'static>; 1] = [DeliveryPointSpecification { transport_service_name: b"udp", transport_service_endpoint_specification: b"host:5000" }];

    #[test]
    fn accepts_valid_parameters() {
        let register_request = RegisterRequest::new(b"name", b"name", 0x0102, 3, Some(&b"data"[..]), Some(&DELIVERY_SPECIFICATION[..])).unwrap();

        assert_eq!(register_request.application_name, b"name");
        assert_eq!(register_request.authority_name, b"name");
        assert_eq!(register_request.unit_number, 0x0102);
        assert_eq!(register_request.role_number, 3);
        assert_eq!(register_request.meta_ams_delivery_point_specification, Some(&b"data"[..]));
        assert_eq!(register_request.delivery_specification, Some(&DELIVERY_SPECIFICATION[..]));
    }

    #[test]
    fn rejects_empty_delivery_specification() {
        assert_eq!(RegisterRequest::new(b"name", b"name", 0x0102, 3, Some(&b"data"[..]), Some(&[])).err(), Some(AsynchronousMessageServiceError::InvalidDeliverySpecification));
    }
}
