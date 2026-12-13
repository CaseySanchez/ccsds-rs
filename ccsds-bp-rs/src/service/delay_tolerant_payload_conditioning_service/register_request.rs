/// CCSDS 734.2-B-1 - E2.1.5.1 Register.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisterRequest {
    pub user_application: u64,
    pub topic_identifier: u64,
    pub elision_function: Option<u64>,
}

impl RegisterRequest {
    /// CCSDS 734.2-B-1 - E2.1.5.1 Register.request
    pub fn new(user_application: u64, topic_identifier: u64, elision_function: Option<u64>) -> Self {
        Self {
            user_application,
            topic_identifier,
            elision_function,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest;

    #[test]
    fn creates_a_register_request() {
        let register_request = RegisterRequest::new(1, 2, Some(3));

        assert_eq!(register_request.user_application, 1);
        assert_eq!(register_request.topic_identifier, 2);
        assert_eq!(register_request.elision_function, Some(3));
    }
}
