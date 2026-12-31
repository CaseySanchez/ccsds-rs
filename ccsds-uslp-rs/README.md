# ccsds-uslp-rs

Implements the [CCSDS 732.1-B-3 Unified Space Data Link Protocol](https://ccsds.org/publications/bluebooks/entry/3287/) standard.

## Dependencies

Each crate below implements a document that CCSDS 732.1-B-3 references normatively (1.7 References).

| Crate | Reference |
| --- | --- |
| [ccsds-cop1-rs](../ccsds-cop1-rs/) | [9] CCSDS 232.1-B-2 Communications Operation Procedure-1 |
| [ccsds-spp-rs](../ccsds-spp-rs/) | [12] CCSDS 133.0-B-2 Space Packet Protocol |
| [ccsds-epp-rs](../ccsds-epp-rs/) | [13] CCSDS 133.1-B-3 Encapsulation Packet Protocol |
| [ccsds-sdls-rs](../ccsds-sdls-rs/) | [15] CCSDS 355.0-B-2 Space Data Link Security Protocol, [16] CCSDS 355.1-B-1 Space Data Link Security Protocol - Extended Procedures |

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the protocol procedures at the sending end (4.2) and the receiving end (4.3), and the managed parameters (5). |
| [service](./src/service/) | Implements the service primitives (3.3 through 3.12) and the service providers at the sending end (4.2) and the receiving end (4.3). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the protocol data units of the Unified Space Data Link Protocol (4.1, D1). |
| [service_data_unit](./src/service_data_unit/) | Implements the service data units (3.2). |

## Conventions

- Poll each `SendingEndOutputs` and `ReceivingEndIndications` until it returns `None`. Dropping one earlier discards the outputs it has not returned.
- Report the accept or reject response of the lower layer to each Transfer Frame through `SendingEndOutputs::response` before the next `poll`. FOP-1 otherwise waits for that response.

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncSendingEnd` and `AsyncReceivingEnd`, which call the service providers and await the Channel Coding Sublayer, the users, and the inputs through the `ccsds-io-rs` traits. |

With `async`:

- The Channel Coding Sublayer at the sending end implements `Deliver<&'a ChannelCodingRequest<'a>>`, so any `ccsds-io-rs` octet link delivers it through `ChannelCodingRequest: AsRef<[u8]>`; at the receiving end it implements `Receive` with `Item<'b> = &'b mut [u8]`, which every `ccsds-io-rs` receiver returns. The COP Management user implements `Deliver<CommunicationsOperationProcedureNotification<Parameters>>`, and the service users implement `Deliver<Indication<'a>>`.
- A Transfer Frame that the Channel Coding Sublayer rejects is reported to FOP-1 through `response(false)`, and the resulting notifications are delivered to the COP Management user; the lower-layer error is not returned. A rejected VCF or MCF request, which has no COP, returns `LowerError`.
- FOP-1 timers stay caller-implemented through `ccsds_cop1_rs::function::Timer`. The caller reports an expiration as `SendingEndInput::TimerExpired`, and the CLCW from the return link as `CommunicationsLinkControlWordReport`. `MasterChannelOperationalControlFieldRequest` and `InsertRequest` produce no output and are applied by `input` without an async method of their own; `Release` releases the pending Transfer Frame Data Fields.
- `run` receives each `SendingEndInput` with `Item<'b> = SendingEndInput<'b, &'b [u8], Parameters>`, applies it, delivers every output, and repeats until an I/O error. The receiving end has one input and no `run`.
- An error of the provider does not end `run`: it is delivered to the user, which implements `Deliver<SendingEndError<...>>` for `run`, and `run` continues unless the user returns an error. The other methods return it.
- Spawning `run` as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The service providers are sans-I/O. Each method takes a primitive, or data received from the channel coding sublayer, and returns the outputs for the caller to deliver. A provider is assembled from one instance of each protocol function per channel, and the caller supplies every pool and buffer.

Both ends of an example share the managed parameters. When a COP is in effect, pass FOP-1 and FARM-1 of [ccsds-cop1-rs](../ccsds-cop1-rs/) to the Virtual Channel Generation and Reception Functions.

| Name | Description |
| --- | --- |
| [transferring_a_packet_over_a_virtual_channel](./examples/transferring_a_packet_over_a_virtual_channel.rs) | Transfers a Space Packet over a Virtual Channel with no COP in effect, from a VCP.request at the sending end to a VCP.indication at the receiving end. |
| [transfer_frame_channel_tokio](./examples/transfer_frame_channel_tokio.rs) | Transfers Space Packets with the sequence-controlled service (COP-1) through `AsyncSendingEnd::run` and `AsyncReceivingEnd` over `ccsds-io-rs` `tokio-channel` channels of `Vec<u8>` on a tokio current-thread runtime, returning each CLCW report of FARM-1 to FOP-1 (`async` feature). |

```sh
cargo run -p ccsds-uslp-rs --example transferring_a_packet_over_a_virtual_channel
cargo run -p ccsds-uslp-rs --features async --example transfer_frame_channel_tokio
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
