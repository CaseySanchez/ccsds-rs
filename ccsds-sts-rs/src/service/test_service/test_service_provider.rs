use crate::service::test_service::TestServiceParameters;
use crate::service::test_service::primitive::test_request::TestRequest;

/// CCSDS 855.0-M-1 - 3 Subnetwork Test Service
pub trait TestServiceProvider<Parameters: TestServiceParameters> {
    type Error;

    /// CCSDS 855.0-M-1 - 3.2.2 TEST.request
    fn test_request(&mut self, test_request: &TestRequest<Parameters>) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod test {
    use crate::service::test_service::primitive::test_request::TestRequest;
    use crate::service::test_service::test::TestParameters;
    use crate::service::test_service::test_service_provider::TestServiceProvider;

    struct RecordingProvider {
        test_address: Option<u16>,
    }

    impl TestServiceProvider<TestParameters> for RecordingProvider {
        type Error = ();

        fn test_request(&mut self, test_request: &TestRequest<TestParameters>) -> Result<(), Self::Error> {
            self.test_address = Some(test_request.test_address);

            Ok(())
        }
    }

    #[test]
    fn accepts_test_request() {
        let mut provider = RecordingProvider { test_address: None };

        assert_eq!(provider.test_request(&TestRequest { test_service_access_point_address: 0x01, test_address: 0x0010 }), Ok(()));
        assert_eq!(provider.test_address, Some(0x0010));
    }
}
