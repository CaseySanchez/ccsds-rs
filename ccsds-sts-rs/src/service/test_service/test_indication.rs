pub use crate::service::test_service::GoNoGo;
pub use crate::service::test_service::TestServiceParameters;
pub use crate::service::test_service::TestStatus;

/// CCSDS 855.0-M-1 - 3.2.3 TEST.indication
pub struct TestIndication<Parameters: TestServiceParameters> {
    pub test_service_access_point_address: Parameters::TestServiceAccessPointAddress,
    pub test_address: Parameters::TestAddress,
    pub test_status: TestStatus<Parameters>,
}
