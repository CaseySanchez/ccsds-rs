# ccsds-sabr-rs

Implements the [CCSDS 734.3-B-1 Schedule-Aware Bundle Routing](https://ccsds.org/publications/bluebooks/entry/3167/) standard.

## Dependencies

Each crate below implements a document that CCSDS 734.3-B-1 references normatively (1.5 References).

| Crate | Reference |
| --- | --- |
| [ccsds-bp-rs](../ccsds-bp-rs/) | [1] CCSDS 734.2-B-1 CCSDS Bundle Protocol Specification |

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the Contact Graph Routing procedures (CCSDS 734.3-B-1 3). |

## Examples

The routing procedures are pure computations over a caller-supplied contact plan, route list, and workspace. Nodes are identified by node number, times are in seconds, ranges are in light seconds, and data rates are in octets per second.

`BundleProtocolRouting` implements the `Routing` trait of [ccsds-bp-rs](../ccsds-bp-rs/) with the same state and procedure. Pass it to `BundleProtocolAgent::new` as the `routing` argument.

| Name | Description |
| --- | --- |
| [selecting_a_route](./examples/selecting_a_route.rs) | Selects a route through a contact plan with `ContactGraphRoutingProcedure` and removes the transmitted bundle from the backlog of the entry node. |
| [routing_bundles_of_the_bundle_protocol_agent](./examples/routing_bundles_of_the_bundle_protocol_agent.rs) | Routes an encoded bundle through the `Routing` methods of `BundleProtocolRouting` in the order the Bundle Protocol Agent calls them. |

```sh
cargo run -p ccsds-sabr-rs --example selecting_a_route
cargo run -p ccsds-sabr-rs --example routing_bundles_of_the_bundle_protocol_agent
```

Each example prints the outputs it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
