pub use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;

use core::time::Duration;
use crate::service::asynchronous_message_service::validate_application_data;
use crate::service::asynchronous_message_service::validate_continuum_number;
use crate::service::asynchronous_message_service::validate_priority;

/// CCSDS 735.1-B-1 - 3.1.11 QUERY.REQUEST
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryRequest<ApplicationData> {
    pub continuum_number_of_destination: u16,
    pub unit_number_of_destination: u16,
    pub module_number_of_destination: u8,
    pub subject_number: i16,
    pub priority: Option<u8>,
    pub flow_label: Option<u8>,
    pub application_data_length: u16,
    pub application_data: Option<ApplicationData>,
    pub term: Option<Duration>,
    pub context: u32,
}

impl<ApplicationData: AsRef<[u8]>> QueryRequest<ApplicationData> {
    /// CCSDS 735.1-B-1 - 3.1.11.2 Semantics
    #[allow(clippy::too_many_arguments)]
    pub fn new(continuum_number_of_destination: u16, unit_number_of_destination: u16, module_number_of_destination: u8, subject_number: i16, priority: Option<u8>, flow_label: Option<u8>, application_data_length: u16, application_data: Option<ApplicationData>, term: Option<Duration>, context: u32) -> Result<Self, AsynchronousMessageServiceError> {
        if let Err(asynchronous_message_service_error) = validate_continuum_number(continuum_number_of_destination) {
            return Err(asynchronous_message_service_error);
        }

        if let Err(asynchronous_message_service_error) = validate_priority(priority) {
            return Err(asynchronous_message_service_error);
        }

        if let Err(asynchronous_message_service_error) = validate_application_data(application_data_length, application_data.as_ref()) {
            return Err(asynchronous_message_service_error);
        }

        Ok(Self {
            continuum_number_of_destination,
            unit_number_of_destination,
            module_number_of_destination,
            subject_number,
            priority,
            flow_label,
            application_data_length,
            application_data,
            term,
            context,
        })
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;
    use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
    use crate::service::asynchronous_message_service::query_request::QueryRequest;

    #[test]
    fn accepts_valid_parameters() {
        let query_request = QueryRequest::new(0x0102, 0x0102, 3, -5, Some(8), Some(8), 4, Some(&b"data"[..]), Some(Duration::from_secs(1)), 7).unwrap();

        assert_eq!(query_request.continuum_number_of_destination, 0x0102);
        assert_eq!(query_request.unit_number_of_destination, 0x0102);
        assert_eq!(query_request.module_number_of_destination, 3);
        assert_eq!(query_request.subject_number, -5);
        assert_eq!(query_request.priority, Some(8));
        assert_eq!(query_request.flow_label, Some(8));
        assert_eq!(query_request.application_data_length, 4);
        assert_eq!(query_request.application_data, Some(&b"data"[..]));
        assert_eq!(query_request.term, Some(Duration::from_secs(1)));
        assert_eq!(query_request.context, 7);
    }

    #[test]
    fn rejects_invalid_continuum_number_of_destination() {
        assert_eq!(QueryRequest::new(0x8000, 0x0102, 3, -5, Some(8), Some(8), 4, Some(&b"data"[..]), Some(Duration::from_secs(1)), 7).err(), Some(AsynchronousMessageServiceError::InvalidContinuumNumber));
    }

    #[test]
    fn rejects_priority_zero() {
        assert_eq!(QueryRequest::new(0x0102, 0x0102, 3, -5, Some(0), Some(8), 4, Some(&b"data"[..]), Some(Duration::from_secs(1)), 7).err(), Some(AsynchronousMessageServiceError::InvalidPriority));
    }

    #[test]
    fn rejects_priority_above_maximum() {
        assert_eq!(QueryRequest::new(0x0102, 0x0102, 3, -5, Some(16), Some(8), 4, Some(&b"data"[..]), Some(Duration::from_secs(1)), 7).err(), Some(AsynchronousMessageServiceError::InvalidPriority));
    }

    #[test]
    fn rejects_application_data_length_mismatch() {
        assert_eq!(QueryRequest::new(0x0102, 0x0102, 3, -5, Some(8), Some(8), 5, Some(&b"data"[..]), Some(Duration::from_secs(1)), 7).err(), Some(AsynchronousMessageServiceError::ApplicationDataLengthMismatch));
    }

    #[test]
    fn rejects_application_data_length_above_maximum() {
        assert_eq!(QueryRequest::new(0x0102, 0x0102, 3, -5, Some(8), Some(8), 65001, None::<&[u8]>, Some(Duration::from_secs(1)), 7).err(), Some(AsynchronousMessageServiceError::InvalidApplicationDataLength));
    }

    #[test]
    fn accepts_absent_application_data() {
        assert!(QueryRequest::new(0x0102, 0x0102, 3, -5, Some(8), Some(8), 0, None::<&[u8]>, Some(Duration::from_secs(1)), 7).is_ok());
    }
}
