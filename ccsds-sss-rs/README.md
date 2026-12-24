# ccsds-sss-rs

Implements the [CCSDS 853.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Synchronisation Service](https://ccsds.org/publications/magentabooks/entry/3298/) standard.

## Dependencies

None. CCSDS 853.0-M-1 contains no normative references (1.7).

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the TIME.request, TIME.indication, EVENT.request, and EVENT.indication primitives (3.2) and the provider and user traits of the Subnetwork Synchronisation Service. |

## Examples

The service is a pair of traits. The protocol providing the service implements `SynchronizationServiceProvider`, and the user implements `SynchronizationServiceUser`. `EventSubscriptions` records the subscriptions that EVENT.request starts and stops (3.2.4.4) in a caller-supplied pool. The caller defines the type of each service parameter that the document leaves to the implementation.

| Name | Description |
| --- | --- |
| [requesting_the_time_and_subscribing_to_an_event](./examples/requesting_the_time_and_subscribing_to_an_event.rs) | Implements `SynchronizationServiceProvider` with a subnetwork that answers a TIME.request with a TIME.indication, starts and stops event subscriptions through EVENT.request in `EventSubscriptions`, and issues an EVENT.indication to each subscriber. |

```sh
cargo run -p ccsds-sss-rs --example requesting_the_time_and_subscribing_to_an_event
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
