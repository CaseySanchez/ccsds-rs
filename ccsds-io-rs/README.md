# ccsds-io-rs

Defines the sender and receiver traits shared by the CCSDS service implementations.

## Traits

| Name | Signature |
| --- | --- |
| [Sender](./src/sender.rs) | `fn send(&mut self, data_unit: &DataUnit) -> impl Future<Output = Result<(), Self::Error>>` |
| [Receiver](./src/receiver.rs) | `fn receive(&mut self, buffer: &mut [u8]) -> impl Future<Output = Result<usize, Self::Error>>` |

Senders are generic over the data unit type. Receivers write octets into a caller-supplied buffer and return the number of octets written.

## Conventions

- `#![no_std]` with no heap allocation.
- Traits return futures and are executor-agnostic. A blocking implementation completes on the first poll, and a blocking caller drives the future with a `block_on` function.
- A service provider may hold partially updated state when a future is dropped before completion. Poll each future to completion.
