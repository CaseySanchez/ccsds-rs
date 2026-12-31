# ccsds-tc-rs

Implements the [CCSDS 232.0-B-4 TC Space Data Link Protocol](https://ccsds.org/publications/bluebooks/entry/3279/) standard.

## Dependencies

Each crate below implements a document that CCSDS 232.0-B-4 references normatively (1.7 References).

| Crate | Reference |
| --- | --- |
| [ccsds-cop1-rs](../ccsds-cop1-rs/) | [4] CCSDS 232.1-B-2 Communications Operation Procedure-1 |
| [ccsds-sdls-rs](../ccsds-sdls-rs/) | [7] CCSDS 355.0-B-1 Space Data Link Security Protocol |

Reference [7] cites CCSDS 355.0-B-1; `ccsds-sdls-rs` implements CCSDS 355.0-B-2.

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the protocol procedures at the sending end (4.3) and the receiving end (4.4), and the managed parameters (5). |
| [service](./src/service/) | Implements the service primitives (3.3 through 3.9) and the service providers at the sending end (4.3) and the receiving end (4.4). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the TC Transfer Frame (4.1.1) and the Communications Link Control Word (4.2.1). |
| [service_data_unit](./src/service_data_unit/) | Implements the Packet, MAP_SDU, and VCA_SDU (3.2). |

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
- FOP-1 timers stay caller-implemented through `ccsds_cop1_rs::function::Timer`. The caller reports an expiration as `SendingEndInput::TimerExpired`, and the CLCW from the return link as `CommunicationsLinkControlWordArrived`.
- `run` receives each `SendingEndInput` with `Item<'b> = SendingEndInput<'b, &'b [u8], Parameters>`, applies it, delivers every output, and repeats until an I/O error. The receiving end has one input and no `run`.
- An error of the provider does not end `run`: it is delivered to the user, which implements `Deliver<SendingEndError<...>>` for `run`, and `run` continues unless the user returns an error. The other methods return it.
- Spawning `run` as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The service providers are sans-I/O. Each method takes a primitive, or data received from the channel coding sublayer, and returns the outputs for the caller to deliver. A provider is assembled from one instance of each protocol function per channel, and the caller supplies every pool and buffer.

| Name | Description |
| --- | --- |
| [transferring_a_packet_with_the_sequence_controlled_service](./examples/transferring_a_packet_with_the_sequence_controlled_service.rs) | Initiates the AD Service of FOP-1 with a Directive.request, passes a VCP.request through the sending end, answers each Transfer Frame with the accept response of the channel coding sublayer, and reads the VCP.indication from the receiving end. |
| [transfer_frame_channel_embassy](./examples/transfer_frame_channel_embassy.rs) | The async sending end (`run`) and receiving end over `ccsds-io-rs` `embassy-channel` channels of `heapless::Vec` on `embassy-executor` (`platform-std`), transferring Space Packets with the Sequence-Controlled Service and returning each CLCW from FARM-1 to FOP-1 over a second channel (`async` feature). |

```sh
cargo run -p ccsds-tc-rs --example transferring_a_packet_with_the_sequence_controlled_service
cargo run -p ccsds-tc-rs --features async --example transfer_frame_channel_embassy
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
