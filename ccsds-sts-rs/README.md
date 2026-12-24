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

| Name | Description |
| --- | --- |
| [testing_a_device](./examples/testing_a_device.rs) | Implements `TestServiceProvider` with a subnetwork that answers each TEST.request with a TEST.indication reporting GO for a responding device and NO-GO with an Additional Test Status for a silent one. |

```sh
cargo run -p ccsds-sts-rs --example testing_a_device
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
