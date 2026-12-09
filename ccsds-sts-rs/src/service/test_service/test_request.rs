pub use crate::service::test_service::TestServiceParameters;

/// CCSDS 855.0-M-1 - 3.2.2 TEST.request
pub struct TestRequest<Parameters: TestServiceParameters> {
    pub test_service_access_point_address: Parameters::TestServiceAccessPointAddress,
    pub test_address: Parameters::TestAddress,
}
