pub use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;

use crate::service::asynchronous_message_service::validate_continuum_number;

/// CCSDS 735.1-B-1 - 3.1.8 CANCEL_SUBSCRIPTION.REQUEST
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelSubscriptionRequest {
    pub subject_number: i16,
    pub continuum_number_of_publishers: u16,
    pub unit_number_of_publishers: u16,
    pub role_number_of_publishers: u8,
}

impl CancelSubscriptionRequest {
    /// CCSDS 735.1-B-1 - 3.1.8.2 Semantics
    pub fn new(subject_number: i16, continuum_number_of_publishers: u16, unit_number_of_publishers: u16, role_number_of_publishers: u8) -> Result<Self, AsynchronousMessageServiceError> {
        if let Err(asynchronous_message_service_error) = validate_continuum_number(continuum_number_of_publishers) {
            return Err(asynchronous_message_service_error);
        }

        Ok(Self {
            subject_number,
            continuum_number_of_publishers,
            unit_number_of_publishers,
            role_number_of_publishers,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
    use crate::service::asynchronous_message_service::cancel_subscription_request::CancelSubscriptionRequest;

    #[test]
    fn accepts_valid_parameters() {
        let cancel_subscription_request = CancelSubscriptionRequest::new(-5, 0x0102, 0x0102, 3).unwrap();

        assert_eq!(cancel_subscription_request.subject_number, -5);
        assert_eq!(cancel_subscription_request.continuum_number_of_publishers, 0x0102);
        assert_eq!(cancel_subscription_request.unit_number_of_publishers, 0x0102);
        assert_eq!(cancel_subscription_request.role_number_of_publishers, 3);
    }

    #[test]
    fn rejects_invalid_continuum_number_of_publishers() {
        assert_eq!(CancelSubscriptionRequest::new(-5, 0x8000, 0x0102, 3).err(), Some(AsynchronousMessageServiceError::InvalidContinuumNumber));
    }
}
