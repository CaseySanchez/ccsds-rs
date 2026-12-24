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

| Name | Description |
| --- | --- |
| [discovering_devices](./examples/discovering_devices.rs) | Implements `DeviceDiscoveryServiceProvider` with a subnetwork that answers a DEVICE_DISCOVERY.request with one DEVICE_DISCOVERY.indication per device found and issues a DEVICE_DISCOVERY_LOSS.indication when a device is lost. |

```sh
cargo run -p ccsds-sdds-rs --example discovering_devices
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
