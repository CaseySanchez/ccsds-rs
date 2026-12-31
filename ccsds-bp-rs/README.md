# ccsds-bp-rs

Implements the [CCSDS 734.2-B-1 Bundle Protocol Specification](https://ccsds.org/publications/bluebooks/entry/3164/) standard.

## Dependencies

Each crate below implements a document that CCSDS 734.2-B-1 references normatively (1.5 References).

| Crate | Reference |
| --- | --- |
| [ccsds-ltp-rs](../ccsds-ltp-rs/) | [6] CCSDS 734.1-B-1 Licklider Transmission Protocol (LTP) for CCSDS |
| [ccsds-epp-rs](../ccsds-epp-rs/) | [8] CCSDS 133.1-B-2 Encapsulation Service |

Reference [8] cites CCSDS 133.1-B-2; `ccsds-epp-rs` implements CCSDS 133.1-B-3.

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the bundle protocol agent procedures (RFC 5050 5, 6), Compressed Bundle Header Encoding (RFC 6260 3), and the DTPC procedures (annex E). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the bundle format (RFC 5050 4), administrative records (RFC 5050 6.1), the "ipn" scheme (RFC 6260 2.1), the ECOS, ACS, and CTEB formats (annexes C, D), and the DTPC PDU (annex E). |
| [service](./src/service/) | Implements the BP service primitives (CCSDS 734.2-B-1 4), the bundle protocol agent service provider (RFC 5050 5), the LTP and Encapsulation Service convergence layer adapters (annex B), and the DTPC service and entity (annex E). |

## Conventions

- Poll `BundleProtocolAgent::poll` until it returns `None` after each input. The forwarding or delivery of a bundle concludes at the call that follows the `poll` that returned it.
- Each `DelayTolerantPayloadConditioningEntity` method that causes outputs returns `DelayTolerantPayloadConditioningEntityOutputs`. Poll them until they return `None`; dropping them earlier discards the outputs not returned.
- Call `expire_timers` of each periodically. Deadlines are evaluated against the caller-supplied `Clock` only when it is called.
- Each convergence layer adapter converts between the primitives of the bundle protocol agent and those of the underlying service; the caller passes them on.

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncBundleProtocolAgent` and `AsyncDelayTolerantPayloadConditioningEntity`, which call the service providers and await their lower layers, users, and clocks through the `ccsds-io-rs` traits. |

With `async`:

- The convergence layer of a bundle protocol agent implements `Deliver<ConvergenceLayerRequest<'a, Neighbor>>` and `Receive` with an `Item<'b>` implementing `ccsds-io-rs` `ReceivedOctets<'b>` (`&'b [u8]` or `&'b mut [u8]`). Its user implements `Deliver<BundleDeliveryIndication<'a, &'a [u8]>>` and `Deliver<LocalBundleIdentifierIndication>`; `send_request` also returns the `LocalBundleIdentifierIndication`, and `input` delivers it.
- The BP service of a DTPC entity implements `Deliver<SendRequest<'a, &'a [u8]>>` and `Receive` with `Item<'b> = BundleDeliveryIndication<'b, &'b [u8]>`. Its user application implements `Deliver<UserApplicationIndication<ItemIndication<'a, &'a [u8]>>>` and `Deliver<FaultIndication>`; a fault returned by `register_request` is delivered to it.
- The convergence layer adapters have no wrapper; the caller passes their primitives on.
- The `Clock` of each also implements `Alarm<Instant = DelayTolerantNetworkingTime>`. `run` waits for the first of an input, a data unit from the lower layer, and `next_expiration`, applies it, delivers every output, and repeats until an I/O error. The inputs implement `Receive` with `Item<'b> = BundleProtocolAgentInput<'b, &'b [u8]>` or `DelayTolerantPayloadConditioningEntityInput<'b, &'b [u8]>`.
- An error of the provider does not end `run`: it is delivered to the user, which implements `Deliver<BundleProtocolAgentError>` or `Deliver<DelayTolerantPayloadConditioningEntityError>` for `run`, and `run` continues unless the user returns an error. The other methods return it. An expiration that fails and stays due is not repeated after 8 failures until another event.
- `next_expiration` omits bundles whose forwarding is contraindicated: `expire_timers` retries them at every call, so the caller retries them by calling `expire_timers` when a route may exist.
- A rejected convergence layer request is returned as `LowerError`; the bundle protocol agent concludes the forwarding at its next call.
- `run` drops the receptions that did not complete, so the inputs and lower layers must not lose a data unit when a `receive` future is dropped before it completes.
- Spawning `run` as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The `BundleProtocolAgent` is sans-I/O. Each method takes a primitive, or a bundle received from a convergence layer, and `poll` returns the bundles to send and the indications to deliver. The caller implements the management information base, the clock, and routing, and supplies every pool and buffer.

| Name | Description |
| --- | --- |
| [sending_a_bundle_between_two_nodes](./examples/sending_a_bundle_between_two_nodes.rs) | Registers ipn:2.1 at node 2, passes a Send.request through the bundle protocol agent of node 1, and hands each convergence layer request to node 2 for a BundleDelivery.indication. |
| [bundle_udp_tokio](./examples/bundle_udp_tokio.rs) | Two `AsyncBundleProtocolAgent`s driven by `run` exchange a bundle over `ccsds-io-rs` `tokio-udp` links on loopback as the convergence layer, with a `Clock` and `Alarm` over `tokio::time`, on a tokio current-thread runtime (`async` feature). |

```sh
cargo run -p ccsds-bp-rs --example sending_a_bundle_between_two_nodes
cargo run -p ccsds-bp-rs --features async --example bundle_udp_tokio
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
