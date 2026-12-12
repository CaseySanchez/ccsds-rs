pub use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;

use crate::service::asynchronous_message_service::validate_continuum_number;

/// CCSDS 735.1-B-1 - 3.1.23 CANCEL_SUBSCRIPTION.INDICATION
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelSubscriptionIndication {
    pub module_number_of_unsubscribing_module: u8,
    pub unit_number_of_unsubscribing_module: u16,
    pub subject_number: i16,
    pub continuum_number_of_publishers: u16,
    pub unit_number_of_publishers: u16,
    pub role_number_of_publishers: u8,
}

impl CancelSubscriptionIndication {
    /// CCSDS 735.1-B-1 - 3.1.23.2 Semantics
    pub fn new(module_number_of_unsubscribing_module: u8, unit_number_of_unsubscribing_module: u16, subject_number: i16, continuum_number_of_publishers: u16, unit_number_of_publishers: u16, role_number_of_publishers: u8) -> Result<Self, AsynchronousMessageServiceError> {
        if let Err(asynchronous_message_service_error) = validate_continuum_number(continuum_number_of_publishers) {
            return Err(asynchronous_message_service_error);
        }

        Ok(Self {
            module_number_of_unsubscribing_module,
            unit_number_of_unsubscribing_module,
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
    use crate::service::asynchronous_message_service::cancel_subscription_indication::CancelSubscriptionIndication;

    #[test]
    fn accepts_valid_parameters() {
        let cancel_subscription_indication = CancelSubscriptionIndication::new(3, 0x0102, -5, 0x0102, 0x0102, 3).unwrap();

        assert_eq!(cancel_subscription_indication.module_number_of_unsubscribing_module, 3);
        assert_eq!(cancel_subscription_indication.unit_number_of_unsubscribing_module, 0x0102);
        assert_eq!(cancel_subscription_indication.subject_number, -5);
        assert_eq!(cancel_subscription_indication.continuum_number_of_publishers, 0x0102);
        assert_eq!(cancel_subscription_indication.unit_number_of_publishers, 0x0102);
        assert_eq!(cancel_subscription_indication.role_number_of_publishers, 3);
    }

    #[test]
    fn rejects_invalid_continuum_number_of_publishers() {
        assert_eq!(CancelSubscriptionIndication::new(3, 0x0102, -5, 0x8000, 0x0102, 3).err(), Some(AsynchronousMessageServiceError::InvalidContinuumNumber));
    }
}
