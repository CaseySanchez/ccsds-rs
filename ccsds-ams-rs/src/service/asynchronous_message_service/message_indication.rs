pub use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;

use crate::service::asynchronous_message_service::validate_application_data;
use crate::service::asynchronous_message_service::validate_continuum_number;
use crate::service::asynchronous_message_service::validate_priority;

/// CCSDS 735.1-B-1 - 3.1.14 MESSAGE.INDICATION
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageIndication<ApplicationData> {
    pub continuum_number_of_source: u16,
    pub unit_number_of_source: u16,
    pub module_number_of_source: u8,
    pub subject_number: i16,
    pub priority: u8,
    pub flow_label: u8,
    pub application_data_length: u16,
    pub application_data: Option<ApplicationData>,
    pub context: Option<u32>,
}

impl<ApplicationData: AsRef<[u8]>> MessageIndication<ApplicationData> {
    /// CCSDS 735.1-B-1 - 3.1.14.2 Semantics
    #[allow(clippy::too_many_arguments)]
    pub fn new(continuum_number_of_source: u16, unit_number_of_source: u16, module_number_of_source: u8, subject_number: i16, priority: u8, flow_label: u8, application_data_length: u16, application_data: Option<ApplicationData>, context: Option<u32>) -> Result<Self, AsynchronousMessageServiceError> {
        if let Err(asynchronous_message_service_error) = validate_continuum_number(continuum_number_of_source) {
            return Err(asynchronous_message_service_error);
        }

        if let Err(asynchronous_message_service_error) = validate_priority(Some(priority)) {
            return Err(asynchronous_message_service_error);
        }

        if let Err(asynchronous_message_service_error) = validate_application_data(application_data_length, application_data.as_ref()) {
            return Err(asynchronous_message_service_error);
        }

        Ok(Self {
            continuum_number_of_source,
            unit_number_of_source,
            module_number_of_source,
            subject_number,
            priority,
            flow_label,
            application_data_length,
            application_data,
            context,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
    use crate::service::asynchronous_message_service::message_indication::MessageIndication;

    #[test]
    fn accepts_valid_parameters() {
        let message_indication = MessageIndication::new(0x0102, 0x0102, 3, -5, 8, 3, 4, Some(&b"data"[..]), Some(7)).unwrap();

        assert_eq!(message_indication.continuum_number_of_source, 0x0102);
        assert_eq!(message_indication.unit_number_of_source, 0x0102);
        assert_eq!(message_indication.module_number_of_source, 3);
        assert_eq!(message_indication.subject_number, -5);
        assert_eq!(message_indication.priority, 8);
        assert_eq!(message_indication.flow_label, 3);
        assert_eq!(message_indication.application_data_length, 4);
        assert_eq!(message_indication.application_data, Some(&b"data"[..]));
        assert_eq!(message_indication.context, Some(7));
    }

    #[test]
    fn rejects_invalid_continuum_number_of_source() {
        assert_eq!(MessageIndication::new(0x8000, 0x0102, 3, -5, 8, 3, 4, Some(&b"data"[..]), Some(7)).err(), Some(AsynchronousMessageServiceError::InvalidContinuumNumber));
    }

    #[test]
    fn rejects_priority_zero() {
        assert_eq!(MessageIndication::new(0x0102, 0x0102, 3, -5, 0, 3, 4, Some(&b"data"[..]), Some(7)).err(), Some(AsynchronousMessageServiceError::InvalidPriority));
    }

    #[test]
    fn rejects_application_data_length_mismatch() {
        assert_eq!(MessageIndication::new(0x0102, 0x0102, 3, -5, 8, 3, 5, Some(&b"data"[..]), Some(7)).err(), Some(AsynchronousMessageServiceError::ApplicationDataLengthMismatch));
    }

    #[test]
    fn rejects_application_data_length_above_maximum() {
        assert_eq!(MessageIndication::new(0x0102, 0x0102, 3, -5, 8, 3, 65001, None::<&[u8]>, Some(7)).err(), Some(AsynchronousMessageServiceError::InvalidApplicationDataLength));
    }

    #[test]
    fn accepts_absent_application_data() {
        assert!(MessageIndication::new(0x0102, 0x0102, 3, -5, 8, 3, 0, None::<&[u8]>, Some(7)).is_ok());
    }
}
