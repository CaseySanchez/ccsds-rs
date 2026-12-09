pub mod test_request;
pub mod test_indication;
pub mod test_service_provider;

use core::convert::Infallible;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestServiceProviderError<SenderError = Infallible, UserError = Infallible> {
    UnmanagedServiceAccessPointAddress,
    SenderError(SenderError),
    UserError(UserError),
}

/// CCSDS 855.0-M-1 - 3.1 Service Parameters
pub trait TestServiceParameters {
    /// CCSDS 855.0-M-1 - 3.1.2 Test Service Access Point Address
    type TestServiceAccessPointAddress;

    /// CCSDS 855.0-M-1 - 3.1.3 Test Address
    type TestAddress;

    /// CCSDS 855.0-M-1 - 3.1.4 Test Status
    type AdditionalTestStatus;
}

/// CCSDS 855.0-M-1 - 3.1.4 Test Status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoNoGo {
    Go,
    NoGo,
}

/// CCSDS 855.0-M-1 - 3.1.4 Test Status
pub struct TestStatus<Parameters: TestServiceParameters> {
    pub go_no_go: GoNoGo,
    pub additional_test_status: Option<Parameters::AdditionalTestStatus>,
}

#[cfg(test)]
pub(crate) mod test {
    use crate::service::test_service::TestServiceParameters;

    pub(crate) struct TestParameters;

    impl TestServiceParameters for TestParameters {
        type TestServiceAccessPointAddress = u8;
        type TestAddress = u16;
        type AdditionalTestStatus = u8;
    }
}
