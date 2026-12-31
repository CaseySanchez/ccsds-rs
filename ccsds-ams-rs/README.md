# ccsds-ams-rs

Implements the [CCSDS 735.1-B-1 Asynchronous Message Service](https://ccsds.org/publications/bluebooks/entry/3149/) standard.

## Dependencies

Each crate below implements a document that CCSDS 735.1-B-1 references normatively (1.4 References).

| Crate | Reference |
| --- | --- |
| [ccsds-time-code-rs](../ccsds-time-code-rs/) | [3] CCSDS 301.0-B-4 Time Code Formats |

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the Meta-AMS configuration procedures (4.2), the Application AMS communication procedures (4.3), and the Remote AMS gateway procedures (4.4). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the AAMS, MAMS, and RAMS protocol data units (5). |
| [service](./src/service/) | Implements the AMS service primitives (3.1), the module, registrar, configuration server, and RAMS gateway service providers (4.2, 4.3, 4.4), and the transport service primitives (3.2). |

## Conventions

- Each input returns the outputs it causes, such as `ModuleOutputs` and `RemoteAmsGatewayOutputs`. Poll them until they return `None`; dropping them earlier discards the outputs not returned.
- Report a transport request that the transport service rejects through `transmission_failed` of the outputs, and deliver the Fault.indication that it returns.
- Call `expire_timers` of each module, registrar, and configuration server periodically. Timers are evaluated against the caller-supplied `Clock` only when it is called.

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncModule`, `AsyncRegistrar`, `AsyncConfigurationServer`, and `AsyncRemoteAmsGateway`, which call the service providers and await their transport services, users, and clocks through the `ccsds-io-rs` traits. |

With `async`:

- Each transport service implements `Deliver<TransportRequest<'a, Address>>` and `Receive` with `Item<'b> = TransportIndication<'b, Address>`. `AsyncModule` holds one for application AMS messages (`lower`) and one for meta-AMS messages (`meta_ams_lower`).
- The user of a module implements `Deliver<Indication<'a>>`; the user of a registrar or configuration server implements `Deliver<MetaAmsIndication>`. The local module of a RAMS gateway implements `Deliver<AssertSubscriptionRequest>`, `Deliver<CancelSubscriptionRequest>`, and `Deliver<SendRequest<&'a [u8]>>`.
- A transport request that the transport service rejects is reported through `transmission_failed`, and the returned indication is delivered to the user; the transport service error is not returned. A RAMS gateway has no `transmission_failed`, so its wrapper returns the error.
- The `Clock` of a module, registrar, or configuration server also implements `Alarm<Instant = Duration>`. `run` waits for the first of an input (module and RAMS gateway), a transport indication from each transport service, and `next_expiration` (module, registrar, configuration server), applies it, delivers every output, and repeats until an I/O error. The inputs implement `Receive` with `Item<'b> = ModuleInput<'b, &'b [u8]>` or `RemoteAmsGatewayInput<Neighbor, &'b [u8]>`.
- An error of the provider does not end `run`: it is delivered to the user, which implements `Deliver<ModuleError<...>>`, `Deliver<RegistrarError<...>>`, `Deliver<ConfigurationServerError<...>>`, or, for a RAMS gateway, whose user is its module, `Deliver<RemoteAmsGatewayError<...>>` for `run`, and `run` continues unless the user returns an error. The other methods return it. An expiration that fails and stays due is not repeated after 8 failures until another event.
- `run` drops the receptions that did not complete, so the inputs and transport services must not lose a data unit when a `receive` future is dropped before it completes.
- Spawning `run` as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The service providers are sans-I/O. Each method takes a primitive, or a transport service data unit received from the transport service, and returns the transport requests to send and the indications to deliver. The caller implements the management information base and the clock, and supplies every pool and buffer.

A cell needs a configuration server and a registrar before modules can register. A registrar accepts registrations once the module loss imputation interval has elapsed since it started.

| Name | Description |
| --- | --- |
| [publishing_a_message_to_a_subscriber](./examples/publishing_a_message_to_a_subscriber.rs) | Starts a configuration server, a registrar, and two modules of one cell through the sync service providers, exchanging MAMS and AAMS PDUs through an in-memory network, and delivers a Publish.request to the subscribing module as a Message.indication. |
| [message_udp_tokio](./examples/message_udp_tokio.rs) | The same cell through `AsyncConfigurationServer`, `AsyncRegistrar`, and two `AsyncModule`s, each driven by `run` over `ccsds-io-rs` `tokio-udp` links on loopback, with a clock over `tokio::time` (`async` feature). |

```sh
cargo run -p ccsds-ams-rs --example publishing_a_message_to_a_subscriber
cargo run -p ccsds-ams-rs --features async --example message_udp_tokio
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
