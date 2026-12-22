# ccsds-io-rs

Defines the async I/O traits used by the opt-in `async` feature of each CCSDS crate.

## Dependencies

None. This crate has no source document.

## Modules

| Name | Description |
| --- | --- |
| [error_type](./src/error_type.rs) | Defines the error type shared by the I/O traits of an implementation. |
| [deliver](./src/deliver.rs) | Defines `Deliver`, which accepts one primitive. |
| [receive](./src/receive.rs) | Defines `Receive`, which produces one received data unit in a caller-supplied buffer. |
| [alarm](./src/alarm.rs) | Defines `Alarm`, which waits until an instant of the clock it is implemented for. |
| [select](./src/select.rs) | Defines `select2`, `select3`, and `select4` and their futures, which complete with the output of the first of two, three, or four futures to complete. |
| [test_support](./src/test_support.rs) | Defines `block_on`, `RecordingDeliver`, and `ReplayReceive` for tests (`test-support` feature). |

## Features

| Name | Description |
| --- | --- |
| `test-support` | Enables the `test_support` module. |

No trait requires `Send`, so implementations may hold non-`Send` values and run on single-threaded executors (e.g., the Embassy thread-mode executor, RTIC, or a tokio `LocalSet`). The crate is `#![no_std]` and has no dependencies.
