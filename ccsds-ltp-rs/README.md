# ccsds-ltp-rs

Implements the [CCSDS 734.1-B-1 Licklider Transmission Protocol](https://ccsds.org/publications/bluebooks/entry/3163/) standard.

## Dependencies

None. CCSDS 734.1-B-1 references CCSDS 133.1-B-2 and 133.0-B-1 normatively (1.6 [9], [11]) for carrying LTP segments (annex B), which this crate does not implement; the caller carries the segments over the underlying service.

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the LTP internal procedures (RFC 5326 6), LTP authentication (RFC 5327 2.1), Service Data Aggregation (7.2), and the management information base (annex C). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the LTP segment structure (RFC 5326 3) and self-delimiting numeric values (RFC 5326 2). |
| [service](./src/service/) | Implements the LTP service primitives (4), the SDA service interface (7.2.2), the underlying communication protocol primitives (RFC 5326 5), and the LTP engine. |

## Conventions

- Each `Engine` method accepts one input and returns the `EngineOutputs` it causes. Poll them until they return `None`; dropping them earlier discards the notices not returned, and leaves the segments not returned queued.
- `EngineOutputs::poll` returns a rejection of the input after the outputs that precede it.
- Call `Engine::expire_timers` at `Engine::next_expiration`, the earliest time at which it has an effect, or periodically. Timers and aggregation time limits are evaluated against the caller-supplied `Clock` only when it is called.

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncEngine`, which calls the `Engine` and awaits the underlying communication protocol, the client service, and the clock through the `ccsds-io-rs` traits. |

With `async`:

- The underlying communication protocol implements `Deliver<SegmentRequest<'a, Address>>` and `Receive` with `Item<'b> = (&'b [u8], Address)`. The client service implements `Deliver<Indication<'a>>` and `Deliver<ServiceDataAggregationIndication<Indication<'a>>>`.
- The `Engine`'s `Clock` also implements `Alarm<Instant = Duration>`, so the wrapper waits on the same clock the `Engine` reads.
- `AsyncEngine::run` waits for the first of an `EngineInput`, a received segment, and `Engine::next_expiration`, applies it, delivers every output, and repeats until an I/O error. The inputs implement `Receive` with `Item<'b> = EngineInput<&'b [u8]>`, copying any client service data into the buffer passed to `receive`.
- An error of the provider does not end `run`: it is delivered to the user, which implements `Deliver<EngineError<...>>` for `run`, and `run` continues unless the user returns an error. The other methods return it. An expiration that fails and stays due is not repeated after 8 failures until another event.
- `run` drops the two receptions that did not complete, so the inputs and the underlying communication protocol must not lose a data unit when a `receive` future is dropped before it completes.
- Spawning `run` as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The `Engine` is sans-I/O. Each method takes a primitive, or a segment received from the underlying communication protocol, and returns the segments to send and the indications to deliver. The caller implements the management information base, the clock, the random number generator, and LTP authentication, and supplies every pool and buffer.

| Name | Description |
| --- | --- |
| [transferring_a_block_reliably](./examples/transferring_a_block_reliably.rs) | Transfers a block that consists only of red-part data between two engines: the receiving engine answers with a report segment, which the sending engine acknowledges before it completes the session. |
| [block_udp_tokio](./examples/block_udp_tokio.rs) | Transfers the same block between two `AsyncEngine`s, each driven by `run` over a `ccsds-io-rs` `tokio-udp` `UdpLink` on loopback, with a clock over `tokio::time`, on a tokio current-thread runtime (`async` feature). |

```sh
cargo run -p ccsds-ltp-rs --example transferring_a_block_reliably
cargo run -p ccsds-ltp-rs --features async --example block_udp_tokio
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
