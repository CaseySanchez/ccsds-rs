pub use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;

use crate::service::asynchronous_message_service::validate_application_data;
use crate::service::asynchronous_message_service::validate_priority;

/// CCSDS 735.1-B-1 - 3.1.9 PUBLISH.REQUEST
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublishRequest<ApplicationData> {
    pub subject_number: i16,
    pub priority: Option<u8>,
    pub flow_label: Option<u8>,
    pub application_data_length: u16,
    pub application_data: Option<ApplicationData>,
    pub context: Option<u32>,
}

impl<ApplicationData: AsRef<[u8]>> PublishRequest<ApplicationData> {
    /// CCSDS 735.1-B-1 - 3.1.9.2 Semantics
    pub fn new(subject_number: i16, priority: Option<u8>, flow_label: Option<u8>, application_data_length: u16, application_data: Option<ApplicationData>, context: Option<u32>) -> Result<Self, AsynchronousMessageServiceError> {
        if let Err(asynchronous_message_service_error) = validate_priority(priority) {
            return Err(asynchronous_message_service_error);
        }

        if let Err(asynchronous_message_service_error) = validate_application_data(application_data_length, application_data.as_ref()) {
            return Err(asynchronous_message_service_error);
        }

        Ok(Self {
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
    use crate::service::asynchronous_message_service::publish_request::PublishRequest;

    #[test]
    fn accepts_valid_parameters() {
        let publish_request = PublishRequest::new(-5, Some(8), Some(8), 4, Some(&b"data"[..]), Some(7)).unwrap();

        assert_eq!(publish_request.subject_number, -5);
        assert_eq!(publish_request.priority, Some(8));
        assert_eq!(publish_request.flow_label, Some(8));
        assert_eq!(publish_request.application_data_length, 4);
        assert_eq!(publish_request.application_data, Some(&b"data"[..]));
        assert_eq!(publish_request.context, Some(7));
    }

    #[test]
    fn rejects_priority_zero() {
        assert_eq!(PublishRequest::new(-5, Some(0), Some(8), 4, Some(&b"data"[..]), Some(7)).err(), Some(AsynchronousMessageServiceError::InvalidPriority));
    }

    #[test]
    fn rejects_priority_above_maximum() {
        assert_eq!(PublishRequest::new(-5, Some(16), Some(8), 4, Some(&b"data"[..]), Some(7)).err(), Some(AsynchronousMessageServiceError::InvalidPriority));
    }

    #[test]
    fn rejects_application_data_length_mismatch() {
        assert_eq!(PublishRequest::new(-5, Some(8), Some(8), 5, Some(&b"data"[..]), Some(7)).err(), Some(AsynchronousMessageServiceError::ApplicationDataLengthMismatch));
    }

    #[test]
    fn rejects_application_data_length_above_maximum() {
        assert_eq!(PublishRequest::new(-5, Some(8), Some(8), 65001, None::<&[u8]>, Some(7)).err(), Some(AsynchronousMessageServiceError::InvalidApplicationDataLength));
    }

    #[test]
    fn accepts_absent_application_data() {
        assert!(PublishRequest::new(-5, Some(8), Some(8), 0, None::<&[u8]>, Some(7)).is_ok());
    }
}
