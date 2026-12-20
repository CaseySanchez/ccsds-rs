pub use crate::service::test_service::TestServiceParameters;

/// CCSDS 855.0-M-1 - 3.2.2 TEST.request
pub struct TestRequest<Parameters: TestServiceParameters> {
    pub test_service_access_point_address: Parameters::TestServiceAccessPointAddress,
    pub test_address: Parameters::TestAddress,
}

#[cfg(test)]
mod test {
    use crate::service::test_service::test::TestParameters;
    use crate::service::test_service::primitive::test_request::TestRequest;

    #[test]
    fn carries_parameters() {
        let test_request = TestRequest::<TestParameters> {
            test_service_access_point_address: 0x01,
            test_address: 0x0010,
        };

        assert_eq!(test_request.test_service_access_point_address, 0x01);
        assert_eq!(test_request.test_address, 0x0010);
    }
}
