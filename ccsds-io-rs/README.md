# ccsds-io-rs

Defines the async I/O traits used by the opt-in `async` feature of each CCSDS crate.

## Dependencies

None without features. This crate has no source document. The runtime features depend on:

- `embassy-sync` (`embassy-channel`).
- `embassy-net` (`embassy-udp`).
- `embedded-io-async` (`stream`).
- `tokio` (`tokio-channel`, `tokio-udp`).

## Modules

| Name | Description |
| --- | --- |
| [error_type](./src/error_type.rs) | Defines the error type shared by the I/O traits of an implementation. |
| [deliver](./src/deliver.rs) | Defines `Deliver`, which accepts one primitive. |
| [receive](./src/receive.rs) | Defines `Receive`, which produces one received data unit in a caller-supplied buffer, and `ReceivedOctets`, which reads its octets whether shared or mutable. |
| [alarm](./src/alarm.rs) | Defines `Alarm`, which waits until an instant of the clock it is implemented for. |
| [framing](./src/framing.rs) | Defines `Framing`, which determines where each data unit in an octet stream ends, and `FixedLengthFraming` for data units of one length. |
| [select](./src/select.rs) | Defines `select2`, `select3`, and `select4` and their futures, which complete with the output of the first of two, three, or four futures to complete. |
| [provider_error](./src/provider_error.rs) | Defines `HandleProviderError`, which decides whether a wrapper returns an error of its provider or delivers it to the user and continues, and `FailedExpiration`, which keeps a wrapper from repeating a failed expiration without end. |
| [embassy](./src/embassy/) | Implements `Deliver` and `Receive` over embassy channels and UDP sockets (`embassy-channel` and `embassy-udp` features). |
| [stream](./src/stream/) | Implements `Deliver` and `Receive` over `embedded-io-async` streams (`stream` feature). |
| [tokio](./src/tokio/) | Implements `Deliver` and `Receive` over tokio channels and UDP sockets (`tokio-channel` and `tokio-udp` features). |
| [test_support](./src/test_support.rs) | Defines `block_on`, `RecordingDeliver`, and `ReplayReceive` for tests (`test-support` feature). |

## Features

| Name | Description |
| --- | --- |
| `test-support` | Enables the `test_support` module. |
| `embassy-channel` | Enables the `embassy::channel` module. |
| `embassy-udp` | Enables the `embassy::udp` module, with the `embassy-net` `medium-ethernet`, `proto-ipv4`, and `udp` features. |
| `stream` | Enables the `stream` module. |
| `tokio-channel` | Enables the `tokio::channel` module. Requires `std`. |
| `tokio-udp` | Enables the `tokio::udp` module. Requires `std`. |

A channel element converts from a data unit through `TryFrom<&[u8]>` and back through `AsRef<[u8]>` (e.g., `heapless::Vec<u8, N>` on embassy, `Vec<u8>` on tokio). Each `receive` copies the element's octets into the caller-supplied buffer, returns them as `&mut [u8]` so that a receiving end may process them in place, and loses no data unit when its future is dropped before it completes.

A stream carries no data unit boundaries, so `StreamReceive` asks a `Framing` for the length of each data unit from its first octets and never reads past its end. Each CCSDS crate whose data unit carries its own length implements `Framing` behind its `async` feature (e.g., `SpacePacketFraming` in `ccsds-spp-rs`, `EncapsulationPacketFraming` in `ccsds-epp-rs`); `FixedLengthFraming` frames fixed-length transfer frames. A tokio stream becomes an `embedded-io-async` stream through `embedded_io_adapters::tokio_1::FromTokio`.

No trait requires `Send`, so implementations may hold non-`Send` values and run on single-threaded executors (e.g., the Embassy thread-mode executor, RTIC, or a tokio `LocalSet`). The crate is `#![no_std]`; only the tokio features link `std`.
