pub use crate::service::test_service::TestServiceParameters;
pub use crate::service::test_service::TestServiceProviderError;
pub use crate::service::test_service::test_indication::TestIndication;
pub use crate::service::test_service::test_request::TestRequest;

use core::convert::Infallible;

use ccsds_io_rs::sender::Sender;

/// CCSDS 855.0-M-1 - 3 Subnetwork Test Service
pub struct TestServiceProvider<'c, Parameters: TestServiceParameters, LowerLayer> {
    pub service_access_point_addresses: &'c [Parameters::TestServiceAccessPointAddress],
    pub sender: LowerLayer,
}

impl<'c, Parameters, LowerLayer> TestServiceProvider<'c, Parameters, LowerLayer>
where
    Parameters: TestServiceParameters,
    Parameters::TestServiceAccessPointAddress: PartialEq,
{
    /// CCSDS 855.0-M-1 - 4.3 MIB Guidance
    pub fn new(service_access_point_addresses: &'c [Parameters::TestServiceAccessPointAddress], sender: LowerLayer) -> Self {
        Self {
            service_access_point_addresses,
            sender,
        }
    }

    /// CCSDS 855.0-M-1 - 3.2.3 TEST.indication
    pub async fn deliver_test_indication<User, UserError>(&self, test_indication: &TestIndication<Parameters>, user: &mut User) -> Result<(), TestServiceProviderError<Infallible, UserError>>
    where
        User: Sender<TestIndication<Parameters>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&test_indication.test_service_access_point_address) {
            return Err(TestServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(test_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(TestServiceProviderError::UserError(user_error)),
        }
    }
}

impl<'c, Parameters, LowerLayer, SenderError> Sender<TestRequest<Parameters>> for TestServiceProvider<'c, Parameters, LowerLayer>
where
    Parameters: TestServiceParameters,
    LowerLayer: Sender<TestRequest<Parameters>, Error = SenderError>,
{
    type Error = TestServiceProviderError<SenderError>;

    /// CCSDS 855.0-M-1 - 3.2.2.4 Effect on Receipt
    async fn send(&mut self, test_request: &TestRequest<Parameters>) -> Result<(), Self::Error> {
        match self.sender.send(test_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(TestServiceProviderError::SenderError(sender_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use core::convert::Infallible;
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::sender::Sender;

    use crate::service::test_service::GoNoGo;
    use crate::service::test_service::TestServiceProviderError;
    use crate::service::test_service::TestStatus;
    use crate::service::test_service::test::TestParameters;
    use crate::service::test_service::test_indication::TestIndication;
    use crate::service::test_service::test_request::TestRequest;
    use crate::service::test_service::test_service_provider::TestServiceProvider;

    const SERVICE_ACCESS_POINT_ADDRESSES: [u8; 1] = [0x01];
    const REACHABLE_TEST_ADDRESS: u16 = 0x0010;

    #[derive(Default)]
    struct Loopback {
        test_request: Option<(u8, u16)>,
    }

    impl Loopback {
        fn test_indication(&self) -> TestIndication<TestParameters> {
            let (test_service_access_point_address, test_address) = match self.test_request {
                Some(test_request) => test_request,
                None => panic!("missing test request"),
            };

            let go_no_go = if test_address == REACHABLE_TEST_ADDRESS {
                GoNoGo::Go
            } else {
                GoNoGo::NoGo
            };

            TestIndication {
                test_service_access_point_address,
                test_address,
                test_status: TestStatus {
                    go_no_go,
                    additional_test_status: None,
                },
            }
        }
    }

    impl Sender<TestRequest<TestParameters>> for Loopback {
        type Error = Infallible;

        async fn send(&mut self, test_request: &TestRequest<TestParameters>) -> Result<(), Self::Error> {
            self.test_request = Some((test_request.test_service_access_point_address, test_request.test_address));

            Ok(())
        }
    }

    #[derive(Default)]
    struct RecordingUser {
        test_address: Option<u16>,
        go_no_go: Option<GoNoGo>,
        additional_test_status: Option<u8>,
    }

    impl Sender<TestIndication<TestParameters>> for RecordingUser {
        type Error = Infallible;

        async fn send(&mut self, test_indication: &TestIndication<TestParameters>) -> Result<(), Self::Error> {
            self.test_address = Some(test_indication.test_address);
            self.go_no_go = Some(test_indication.test_status.go_no_go);
            self.additional_test_status = test_indication.test_status.additional_test_status;

            Ok(())
        }
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    #[test]
    fn verifies_test_address_end_to_end() {
        let mut provider = TestServiceProvider::<TestParameters, Loopback>::new(&SERVICE_ACCESS_POINT_ADDRESSES, Loopback::default());
        let mut user = RecordingUser::default();

        assert_eq!(block_on(provider.send(&TestRequest::<TestParameters> { test_service_access_point_address: 0x01, test_address: REACHABLE_TEST_ADDRESS })), Ok(()));
        assert_eq!(block_on(provider.deliver_test_indication(&provider.sender.test_indication(), &mut user)), Ok(()));
        assert_eq!(user.test_address, Some(REACHABLE_TEST_ADDRESS));
        assert_eq!(user.go_no_go, Some(GoNoGo::Go));
    }

    #[test]
    fn reports_unreachable_test_address_end_to_end() {
        let mut provider = TestServiceProvider::<TestParameters, Loopback>::new(&SERVICE_ACCESS_POINT_ADDRESSES, Loopback::default());
        let mut user = RecordingUser::default();

        assert_eq!(block_on(provider.send(&TestRequest::<TestParameters> { test_service_access_point_address: 0x01, test_address: 0x0020 })), Ok(()));
        assert_eq!(block_on(provider.deliver_test_indication(&provider.sender.test_indication(), &mut user)), Ok(()));
        assert_eq!(user.go_no_go, Some(GoNoGo::NoGo));
    }

    #[test]
    fn carries_additional_test_status() {
        let provider = TestServiceProvider::<TestParameters, Loopback>::new(&SERVICE_ACCESS_POINT_ADDRESSES, Loopback::default());
        let mut user = RecordingUser::default();
        let test_indication = TestIndication::<TestParameters> {
            test_service_access_point_address: 0x01,
            test_address: REACHABLE_TEST_ADDRESS,
            test_status: TestStatus {
                go_no_go: GoNoGo::Go,
                additional_test_status: Some(0x05),
            },
        };

        assert_eq!(block_on(provider.deliver_test_indication(&test_indication, &mut user)), Ok(()));
        assert_eq!(user.additional_test_status, Some(0x05));
    }

    #[test]
    fn rejects_unmanaged_test_service_access_point_address() {
        let mut provider = TestServiceProvider::<TestParameters, Loopback>::new(&SERVICE_ACCESS_POINT_ADDRESSES, Loopback::default());
        let mut user = RecordingUser::default();

        assert_eq!(block_on(provider.send(&TestRequest::<TestParameters> { test_service_access_point_address: 0x02, test_address: REACHABLE_TEST_ADDRESS })), Ok(()));
        assert_eq!(block_on(provider.deliver_test_indication(&provider.sender.test_indication(), &mut user)), Err(TestServiceProviderError::UnmanagedServiceAccessPointAddress));
        assert_eq!(user.go_no_go, None);
    }
}
