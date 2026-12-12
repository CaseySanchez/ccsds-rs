pub use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
pub use crate::service::asynchronous_message_service::ServiceMode;

use crate::service::asynchronous_message_service::validate_continuum_number;
use crate::service::asynchronous_message_service::validate_priority;

/// CCSDS 735.1-B-1 - 3.1.7 ASSERT_SUBSCRIPTION.REQUEST
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssertSubscriptionRequest {
    pub subject_number: i16,
    pub service_mode: ServiceMode,
    pub priority: Option<u8>,
    pub flow_label: Option<u8>,
    pub continuum_number_of_publishers: u16,
    pub unit_number_of_publishers: u16,
    pub role_number_of_publishers: u8,
}

impl AssertSubscriptionRequest {
    /// CCSDS 735.1-B-1 - 3.1.7.2 Semantics
    pub fn new(subject_number: i16, service_mode: ServiceMode, priority: Option<u8>, flow_label: Option<u8>, continuum_number_of_publishers: u16, unit_number_of_publishers: u16, role_number_of_publishers: u8) -> Result<Self, AsynchronousMessageServiceError> {
        if let Err(asynchronous_message_service_error) = validate_priority(priority) {
            return Err(asynchronous_message_service_error);
        }

        if let Err(asynchronous_message_service_error) = validate_continuum_number(continuum_number_of_publishers) {
            return Err(asynchronous_message_service_error);
        }

        Ok(Self {
            subject_number,
            service_mode,
            priority,
            flow_label,
            continuum_number_of_publishers,
            unit_number_of_publishers,
            role_number_of_publishers,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
    use crate::service::asynchronous_message_service::Diligence;
    use crate::service::asynchronous_message_service::Sequence;
    use crate::service::asynchronous_message_service::ServiceMode;
    use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;

    #[test]
    fn accepts_valid_parameters() {
        let assert_subscription_request = AssertSubscriptionRequest::new(-5, ServiceMode { sequence: Sequence::TransmissionOrder, diligence: Diligence::Assured }, Some(8), Some(8), 0x0102, 0x0102, 3).unwrap();

        assert_eq!(assert_subscription_request.subject_number, -5);
        assert_eq!(assert_subscription_request.service_mode, ServiceMode { sequence: Sequence::TransmissionOrder, diligence: Diligence::Assured });
        assert_eq!(assert_subscription_request.priority, Some(8));
        assert_eq!(assert_subscription_request.flow_label, Some(8));
        assert_eq!(assert_subscription_request.continuum_number_of_publishers, 0x0102);
        assert_eq!(assert_subscription_request.unit_number_of_publishers, 0x0102);
        assert_eq!(assert_subscription_request.role_number_of_publishers, 3);
    }

    #[test]
    fn rejects_priority_zero() {
        assert_eq!(AssertSubscriptionRequest::new(-5, ServiceMode { sequence: Sequence::TransmissionOrder, diligence: Diligence::Assured }, Some(0), Some(8), 0x0102, 0x0102, 3).err(), Some(AsynchronousMessageServiceError::InvalidPriority));
    }

    #[test]
    fn rejects_priority_above_maximum() {
        assert_eq!(AssertSubscriptionRequest::new(-5, ServiceMode { sequence: Sequence::TransmissionOrder, diligence: Diligence::Assured }, Some(16), Some(8), 0x0102, 0x0102, 3).err(), Some(AsynchronousMessageServiceError::InvalidPriority));
    }

    #[test]
    fn rejects_invalid_continuum_number_of_publishers() {
        assert_eq!(AssertSubscriptionRequest::new(-5, ServiceMode { sequence: Sequence::TransmissionOrder, diligence: Diligence::Assured }, Some(8), Some(8), 0x8000, 0x0102, 3).err(), Some(AsynchronousMessageServiceError::InvalidContinuumNumber));
    }
}
