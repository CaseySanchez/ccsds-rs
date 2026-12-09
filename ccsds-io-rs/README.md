# ccsds-io-rs

Defines the synchronous and asynchronous sender and receiver traits shared by the CCSDS service implementations.

## Traits

| Name | Signature |
| --- | --- |
| [SyncSender](./src/sync_sender.rs) | `fn send(&mut self, data_unit: &DataUnit) -> Result<(), Self::Error>` |
| [AsyncSender](./src/async_sender.rs) | `fn send(&mut self, data_unit: &DataUnit) -> impl Future<Output = Result<(), Self::Error>>` |
| [SyncReceiver](./src/sync_receiver.rs) | `fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error>` |
| [AsyncReceiver](./src/async_receiver.rs) | `fn receive(&mut self, buffer: &mut [u8]) -> impl Future<Output = Result<usize, Self::Error>>` |

Senders are generic over the data unit type. Receivers write octets into a caller-supplied buffer and return the number of octets written.

## Conventions

- `#![no_std]` with no heap allocation.
- Asynchronous traits return futures and are executor-agnostic.
