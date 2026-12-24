//! Implements the Test Service traits with a subnetwork that tests the device at each TEST.request Test Address and issues a TEST.indication with its Test Status.

use ccsds_sts_rs::service::test_service::GoNoGo;
use ccsds_sts_rs::service::test_service::TestServiceParameters;
use ccsds_sts_rs::service::test_service::TestStatus;
use ccsds_sts_rs::service::test_service::primitive::test_indication::TestIndication;
use ccsds_sts_rs::service::test_service::primitive::test_request::TestRequest;
use ccsds_sts_rs::service::test_service::test_service_provider::TestServiceProvider;
use ccsds_sts_rs::service::test_service::test_service_user::TestServiceUser;

const TEST_SERVICE_ACCESS_POINT_ADDRESS: u8 = 0x01;
const RESPONDING_TEST_ADDRESS: u16 = 0x0010;
const SILENT_TEST_ADDRESS: u16 = 0x0020;
const NO_RESPONSE: u8 = 0xFF;

// The caller defines the type of each service parameter that the document leaves to the implementation.
struct Parameters;

impl TestServiceParameters for Parameters {
    type TestServiceAccessPointAddress = u8;
    type TestAddress = u16;
    type AdditionalTestStatus = u8;
}

struct User {
    go_no_go: Option<GoNoGo>,
    additional_test_status: Option<u8>,
}

impl TestServiceUser<Parameters> for User {
    type Error = core::convert::Infallible;

    // TEST.indication
    fn test_indication(&mut self, test_indication: TestIndication<Parameters>) -> Result<(), Self::Error> {
        println!("testing_a_device: TEST.indication address {:#04X}, Test Address {:#06X}, {:?}, Additional Test Status {:?}", test_indication.test_service_access_point_address, test_indication.test_address, test_indication.test_status.go_no_go, test_indication.test_status.additional_test_status);

        self.go_no_go = Some(test_indication.test_status.go_no_go);
        self.additional_test_status = test_indication.test_status.additional_test_status;

        Ok(())
    }
}

// The protocol providing the service tests the device and issues TEST.indication to the user.
struct Subnetwork<'u> {
    responding_test_address: u16,
    user: &'u mut User,
}

impl TestServiceProvider<Parameters> for Subnetwork<'_> {
    type Error = core::convert::Infallible;

    // TEST.request
    fn test_request(&mut self, test_request: &TestRequest<Parameters>) -> Result<(), Self::Error> {
        // This subnetwork reports a device that does not respond as NO-GO with a mission-defined Additional Test Status.
        let test_status = if test_request.test_address == self.responding_test_address {
            TestStatus { go_no_go: GoNoGo::Go, additional_test_status: None }
        } else {
            TestStatus { go_no_go: GoNoGo::NoGo, additional_test_status: Some(NO_RESPONSE) }
        };

        self.user.test_indication(TestIndication { test_service_access_point_address: test_request.test_service_access_point_address, test_address: test_request.test_address, test_status })
    }
}

fn run() -> Result<(), &'static str> {
    let mut user = User { go_no_go: None, additional_test_status: None };
    let mut subnetwork = Subnetwork { responding_test_address: RESPONDING_TEST_ADDRESS, user: &mut user };

    // TEST.request for the responding device.
    if subnetwork.test_request(&TestRequest { test_service_access_point_address: TEST_SERVICE_ACCESS_POINT_ADDRESS, test_address: RESPONDING_TEST_ADDRESS }).is_err() {
        return Err("test request failed");
    }

    if subnetwork.user.go_no_go != Some(GoNoGo::Go) || subnetwork.user.additional_test_status.is_some() {
        return Err("unexpected test status of the responding device");
    }

    // TEST.request for the silent device.
    if subnetwork.test_request(&TestRequest { test_service_access_point_address: TEST_SERVICE_ACCESS_POINT_ADDRESS, test_address: SILENT_TEST_ADDRESS }).is_err() {
        return Err("test request failed");
    }

    if user.go_no_go != Some(GoNoGo::NoGo) || user.additional_test_status != Some(NO_RESPONSE) {
        return Err("unexpected test status of the silent device");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("testing_a_device: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("testing_a_device: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
