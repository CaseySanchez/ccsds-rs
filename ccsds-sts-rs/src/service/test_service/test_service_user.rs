use crate::service::test_service::TestServiceParameters;
use crate::service::test_service::primitive::test_indication::TestIndication;

/// CCSDS 855.0-M-1 - 3 Subnetwork Test Service
pub trait TestServiceUser<Parameters: TestServiceParameters> {
    type Error;

    /// CCSDS 855.0-M-1 - 3.2.3 TEST.indication
    fn test_indication(&mut self, test_indication: TestIndication<Parameters>) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod test {
    use crate::service::test_service::GoNoGo;
    use crate::service::test_service::TestStatus;
    use crate::service::test_service::primitive::test_indication::TestIndication;
    use crate::service::test_service::test::TestParameters;
    use crate::service::test_service::test_service_user::TestServiceUser;

    struct RecordingUser {
        go_no_go: Option<GoNoGo>,
    }

    impl TestServiceUser<TestParameters> for RecordingUser {
        type Error = ();

        fn test_indication(&mut self, test_indication: TestIndication<TestParameters>) -> Result<(), Self::Error> {
            self.go_no_go = Some(test_indication.test_status.go_no_go);

            Ok(())
        }
    }

    #[test]
    fn accepts_test_indication() {
        let mut user = RecordingUser { go_no_go: None };

        assert_eq!(user.test_indication(TestIndication { test_service_access_point_address: 0x01, test_address: 0x0010, test_status: TestStatus { go_no_go: GoNoGo::NoGo, additional_test_status: None } }), Ok(()));
        assert_eq!(user.go_no_go, Some(GoNoGo::NoGo));
    }
}
