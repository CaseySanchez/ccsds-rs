pub use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
pub use crate::service::asynchronous_message_service::ServiceMode;

use crate::service::asynchronous_message_service::validate_continuum_number;
use crate::service::asynchronous_message_service::validate_priority;

/// CCSDS 735.1-B-1 - 3.1.22 ASSERT_SUBSCRIPTION.INDICATION
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssertSubscriptionIndication {
    pub module_number_of_subscribing_module: u8,
    pub unit_number_of_subscribing_module: u16,
    pub subject_number: i16,
    pub service_mode: ServiceMode,
    pub priority: u8,
    pub flow_label: u8,
    pub continuum_number_of_publishers: u16,
    pub unit_number_of_publishers: u16,
    pub role_number_of_publishers: u8,
}

impl AssertSubscriptionIndication {
    /// CCSDS 735.1-B-1 - 3.1.22.2 Semantics
    #[allow(clippy::too_many_arguments)]
    pub fn new(module_number_of_subscribing_module: u8, unit_number_of_subscribing_module: u16, subject_number: i16, service_mode: ServiceMode, priority: u8, flow_label: u8, continuum_number_of_publishers: u16, unit_number_of_publishers: u16, role_number_of_publishers: u8) -> Result<Self, AsynchronousMessageServiceError> {
        if let Err(asynchronous_message_service_error) = validate_priority(Some(priority)) {
            return Err(asynchronous_message_service_error);
        }

        if let Err(asynchronous_message_service_error) = validate_continuum_number(continuum_number_of_publishers) {
            return Err(asynchronous_message_service_error);
        }

        Ok(Self {
            module_number_of_subscribing_module,
            unit_number_of_subscribing_module,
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
    use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;

    #[test]
    fn accepts_valid_parameters() {
        let assert_subscription_indication = AssertSubscriptionIndication::new(3, 0x0102, -5, ServiceMode { sequence: Sequence::TransmissionOrder, diligence: Diligence::Assured }, 8, 3, 0x0102, 0x0102, 3).unwrap();

        assert_eq!(assert_subscription_indication.module_number_of_subscribing_module, 3);
        assert_eq!(assert_subscription_indication.unit_number_of_subscribing_module, 0x0102);
        assert_eq!(assert_subscription_indication.subject_number, -5);
        assert_eq!(assert_subscription_indication.service_mode, ServiceMode { sequence: Sequence::TransmissionOrder, diligence: Diligence::Assured });
        assert_eq!(assert_subscription_indication.priority, 8);
        assert_eq!(assert_subscription_indication.flow_label, 3);
        assert_eq!(assert_subscription_indication.continuum_number_of_publishers, 0x0102);
        assert_eq!(assert_subscription_indication.unit_number_of_publishers, 0x0102);
        assert_eq!(assert_subscription_indication.role_number_of_publishers, 3);
    }

    #[test]
    fn rejects_priority_zero() {
        assert_eq!(AssertSubscriptionIndication::new(3, 0x0102, -5, ServiceMode { sequence: Sequence::TransmissionOrder, diligence: Diligence::Assured }, 0, 3, 0x0102, 0x0102, 3).err(), Some(AsynchronousMessageServiceError::InvalidPriority));
    }

    #[test]
    fn rejects_invalid_continuum_number_of_publishers() {
        assert_eq!(AssertSubscriptionIndication::new(3, 0x0102, -5, ServiceMode { sequence: Sequence::TransmissionOrder, diligence: Diligence::Assured }, 8, 3, 0x8000, 0x0102, 3).err(), Some(AsynchronousMessageServiceError::InvalidContinuumNumber));
    }
}
