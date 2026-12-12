
/// CCSDS 735.1-B-1 - 3.1.4 UNREGISTER.REQUEST
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnregisterRequest {
    pub module_number: u8,
}

impl UnregisterRequest {
    /// CCSDS 735.1-B-1 - 3.1.4.2 Semantics
    pub fn new(module_number: u8) -> Self {
        Self {
            module_number,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::service::asynchronous_message_service::unregister_request::UnregisterRequest;

    #[test]
    fn accepts_valid_parameters() {
        let unregister_request = UnregisterRequest::new(3);

        assert_eq!(unregister_request.module_number, 3);
    }
}
