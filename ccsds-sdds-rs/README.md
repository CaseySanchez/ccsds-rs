# ccsds-sdds-rs

Implements the [CCSDS 854.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Device Discovery Service](https://ccsds.org/publications/magentabooks/entry/3299/) standard.

## Dependencies

None. CCSDS 854.0-M-1 contains no normative references (1.7).

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the DEVICE_DISCOVERY.request, DEVICE_DISCOVERY.indication, and DEVICE_DISCOVERY_LOSS.indication primitives (3.2) and the provider and user traits of the Subnetwork Device Discovery Service. |

## Examples

The service is a pair of traits. The protocol providing the service implements `DeviceDiscoveryServiceProvider`, and the user implements `DeviceDiscoveryServiceUser`. The caller defines the type of each service parameter that the document leaves to the implementation.

### Discovering Devices

```rust
use ccsds_sdds_rs::service::device_discovery_service::DeviceDiscoveryServiceParameters;
use ccsds_sdds_rs::service::device_discovery_service::device_discovery_service_provider::DeviceDiscoveryServiceProvider;
use ccsds_sdds_rs::service::device_discovery_service::device_discovery_service_user::DeviceDiscoveryServiceUser;
use ccsds_sdds_rs::service::device_discovery_service::primitive::device_discovery_indication::DeviceDiscoveryIndication;
use ccsds_sdds_rs::service::device_discovery_service::primitive::device_discovery_loss_indication::DeviceDiscoveryLossIndication;
use ccsds_sdds_rs::service::device_discovery_service::primitive::device_discovery_request::DeviceDiscoveryRequest;

struct Parameters;

impl DeviceDiscoveryServiceParameters for Parameters {
    type DeviceDiscoveryServiceAccessPointAddress = u8;
    type DeviceAddress = u16;
    type DeviceMetadata = u32;
}

struct User {
    discovered: usize,
}

impl DeviceDiscoveryServiceUser<Parameters> for User {
    type Error = ();

    // DEVICE_DISCOVERY.indication
    fn device_discovery_indication(&mut self, _device_discovery_indication: DeviceDiscoveryIndication<Parameters>) -> Result<(), Self::Error> {
        self.discovered += 1;

        Ok(())
    }

    // DEVICE_DISCOVERY_LOSS.indication
    fn device_discovery_loss_indication(&mut self, _device_discovery_loss_indication: DeviceDiscoveryLossIndication<Parameters>) -> Result<(), Self::Error> {
        self.discovered -= 1;

        Ok(())
    }
}

// The protocol providing the service searches the subnetwork and issues one DEVICE_DISCOVERY.indication per device found.
struct Subnetwork<'u> {
    device_addresses: [u16; 2],
    user: &'u mut User,
}

impl DeviceDiscoveryServiceProvider<Parameters> for Subnetwork<'_> {
    type Error = ();

    // DEVICE_DISCOVERY.request
    fn device_discovery_request(&mut self, device_discovery_request: &DeviceDiscoveryRequest<Parameters>) -> Result<(), Self::Error> {
        for device_address in self.device_addresses {
            let device_discovery_indication = DeviceDiscoveryIndication {
                device_discovery_service_access_point_address: device_discovery_request.device_discovery_service_access_point_address,
                device_address,
                device_metadata: None,
            };

            if let Err(user_error) = self.user.device_discovery_indication(device_discovery_indication) {
                return Err(user_error);
            }
        }

        Ok(())
    }
}

let mut user = User { discovered: 0 };
let mut subnetwork = Subnetwork { device_addresses: [0x0010, 0x0020], user: &mut user };

assert_eq!(subnetwork.device_discovery_request(&DeviceDiscoveryRequest { device_discovery_service_access_point_address: 0x01 }), Ok(()));
assert_eq!(user.discovered, 2);
```
