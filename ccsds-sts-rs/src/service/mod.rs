pub mod test_service;

#[cfg(test)]
mod test {
    use crate::service::test_service::GoNoGo;
    use crate::service::test_service::TestStatus;
    use crate::service::test_service::primitive::test_indication::TestIndication;
    use crate::service::test_service::primitive::test_request::TestRequest;
    use crate::service::test_service::test::TestParameters;
    use crate::service::test_service::test_service_provider::TestServiceProvider;
    use crate::service::test_service::test_service_user::TestServiceUser;

    struct TestUser {
        test_results: [Option<(u16, GoNoGo)>; 2],
        count: usize,
    }

    impl TestServiceUser<TestParameters> for TestUser {
        type Error = ();

        fn test_indication(&mut self, test_indication: TestIndication<TestParameters>) -> Result<(), Self::Error> {
            match self.test_results.get_mut(self.count) {
                Some(test_result) => *test_result = Some((test_indication.test_address, test_indication.test_status.go_no_go)),
                None => return Err(()),
            }

            self.count += 1;

            Ok(())
        }
    }

    struct TestSubnetwork<'u> {
        failed_test_address: u16,
        user: &'u mut TestUser,
    }

    impl TestServiceProvider<TestParameters> for TestSubnetwork<'_> {
        type Error = ();

        fn test_request(&mut self, test_request: &TestRequest<TestParameters>) -> Result<(), Self::Error> {
            let go_no_go = match test_request.test_address == self.failed_test_address {
                true => GoNoGo::NoGo,
                false => GoNoGo::Go,
            };

            self.user.test_indication(TestIndication {
                test_service_access_point_address: test_request.test_service_access_point_address,
                test_address: test_request.test_address,
                test_status: TestStatus { go_no_go, additional_test_status: None },
            })
        }
    }

    #[test]
    fn reports_test_status_end_to_end() {
        let mut user = TestUser { test_results: [None, None], count: 0 };
        let mut subnetwork = TestSubnetwork { failed_test_address: 0x0020, user: &mut user };

        assert_eq!(subnetwork.test_request(&TestRequest { test_service_access_point_address: 0x01, test_address: 0x0010 }), Ok(()));
        assert_eq!(subnetwork.test_request(&TestRequest { test_service_access_point_address: 0x01, test_address: 0x0020 }), Ok(()));
        assert_eq!(subnetwork.test_request(&TestRequest { test_service_access_point_address: 0x01, test_address: 0x0030 }), Err(()));
        assert_eq!(user.test_results, [Some((0x0010, GoNoGo::Go)), Some((0x0020, GoNoGo::NoGo))]);
    }
}
