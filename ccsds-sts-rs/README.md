# ccsds-sts-rs

Implements the [CCSDS 855.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Test Service](https://ccsds.org/publications/magentabooks/entry/3300/) standard.

## Dependencies

None. CCSDS 855.0-M-1 contains no normative references (1.7).

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the TEST.request and TEST.indication primitives (3.2) and the provider and user traits of the Subnetwork Test Service. |

## Examples

The service is a pair of traits. The protocol providing the service implements `TestServiceProvider`, and the user implements `TestServiceUser`. The caller defines the type of each service parameter that the document leaves to the implementation.

### Testing a Device

```rust
use ccsds_sts_rs::service::test_service::GoNoGo;
use ccsds_sts_rs::service::test_service::TestServiceParameters;
use ccsds_sts_rs::service::test_service::TestStatus;
use ccsds_sts_rs::service::test_service::primitive::test_indication::TestIndication;
use ccsds_sts_rs::service::test_service::primitive::test_request::TestRequest;
use ccsds_sts_rs::service::test_service::test_service_provider::TestServiceProvider;
use ccsds_sts_rs::service::test_service::test_service_user::TestServiceUser;

struct Parameters;

impl TestServiceParameters for Parameters {
    type TestServiceAccessPointAddress = u8;
    type TestAddress = u16;
    type AdditionalTestStatus = u8;
}

struct User {
    go_no_go: Option<GoNoGo>,
}

impl TestServiceUser<Parameters> for User {
    type Error = ();

    // TEST.indication
    fn test_indication(&mut self, test_indication: TestIndication<Parameters>) -> Result<(), Self::Error> {
        self.go_no_go = Some(test_indication.test_status.go_no_go);

        Ok(())
    }
}

// The protocol providing the service tests the device and issues TEST.indication to the user.
struct Subnetwork<'u> {
    user: &'u mut User,
}

impl TestServiceProvider<Parameters> for Subnetwork<'_> {
    type Error = ();

    // TEST.request
    fn test_request(&mut self, test_request: &TestRequest<Parameters>) -> Result<(), Self::Error> {
        self.user.test_indication(TestIndication {
            test_service_access_point_address: test_request.test_service_access_point_address,
            test_address: test_request.test_address,
            test_status: TestStatus { go_no_go: GoNoGo::Go, additional_test_status: None },
        })
    }
}

let mut user = User { go_no_go: None };
let mut subnetwork = Subnetwork { user: &mut user };

assert_eq!(subnetwork.test_request(&TestRequest { test_service_access_point_address: 0x01, test_address: 0x0010 }), Ok(()));
assert_eq!(user.go_no_go, Some(GoNoGo::Go));
```
