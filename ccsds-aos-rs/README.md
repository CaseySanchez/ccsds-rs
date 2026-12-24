# ccsds-aos-rs

Implements the [CCSDS 732.0-B-5 AOS Space Data Link Protocol](https://ccsds.org/publications/bluebooks/entry/4547/) standard.

## Dependencies

Each crate below implements a document that CCSDS 732.0-B-5 references normatively (1.7 References).

| Crate | Reference |
| --- | --- |
| [ccsds-spp-rs](../ccsds-spp-rs/) | [8] CCSDS 133.0-B-2 Space Packet Protocol |
| [ccsds-epp-rs](../ccsds-epp-rs/) | [9] CCSDS 133.1-B-3 Encapsulation Packet Protocol |
| [ccsds-sdls-rs](../ccsds-sdls-rs/) | [10] CCSDS 355.0-B-2 Space Data Link Security Protocol, [11] CCSDS 355.1-B-1 Space Data Link Security Protocol - Extended Procedures |

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the protocol procedures at the sending end (4.2) and the receiving end (4.3), and the managed parameters (5). |
| [service](./src/service/) | Implements the service primitives (3.3 through 3.9) and the service providers at the sending end (4.2) and the receiving end (4.3). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the AOS Transfer Frame (4.1). |
| [service_data_unit](./src/service_data_unit/) | Implements the Packet, Bitstream Data, VCA_SDU, OCF_SDU, and IN_SDU (3.2). |

## Conventions

- Poll each `ChannelCodingRequests` and `ReceivingEndIndications` until it returns `None`. Dropping one earlier discards the outputs it has not returned.
- Call `SendingEnd::release` or `SendingEnd::release_virtual_channel` when a Transfer Frame must be released before the data supplied so far fills it, or when an OID Transfer Frame is required.

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncSendingEnd` and `AsyncReceivingEnd`, which call the service providers and await the Channel Coding Sublayer and the users through the `ccsds-io-rs` traits. |

With `async`:

- The Channel Coding Sublayer at the sending end implements `Deliver<&'a ChannelCodingRequest<'a>>`, so any `ccsds-io-rs` octet link delivers it through `ChannelCodingRequest: AsRef<[u8]>`; at the receiving end it implements `Receive` with `Item<'b> = &'b mut [u8]`, which every `ccsds-io-rs` receiver returns. The service users implement `Deliver<Indication<'a>>`.
- A Transfer Frame that the Channel Coding Sublayer rejects returns `LowerError`, and the Transfer Frames not yet delivered from that request are discarded.
- Methods that return no output (the Insert and OCF requests and `frame_loss_signal`) have no async counterpart; call them through `sending_end_mut()` or `receiving_end_mut()`.
- Neither end has timers or more than one input, so neither has `run`.
- Spawning a wrapper as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The service providers are sans-I/O. Each method takes a primitive, or Transfer Frames received from the channel coding sublayer, and returns the outputs for the caller to deliver. A provider is assembled from one instance of each protocol function per channel, and the caller supplies every pool and buffer.

Both ends share the managed parameters. The sending end fills the M_PDU Packet Zone with Packets and returns a Transfer Frame when the zone is full or when it is released. The receiving end extracts the Packets and discards the Idle Packet that fills the remainder.

| Name | Description |
| --- | --- |
| [transferring_a_packet_over_a_virtual_channel](./examples/transferring_a_packet_over_a_virtual_channel.rs) | Passes a VCP.request through the sending end, releases the Transfer Frame, and extracts the Packet from it through the receiving end into a VCP.indication. |
| [transfer_frame_udp_tokio](./examples/transfer_frame_udp_tokio.rs) | The async sending and receiving ends over two `ccsds-io-rs` `tokio-udp` links on loopback, one Transfer Frame per datagram, on a tokio current-thread runtime (`async` feature). |
| [transfer_frame_channel_embassy](./examples/transfer_frame_channel_embassy.rs) | The async sending and receiving ends over a `ccsds-io-rs` `embassy-channel` channel of `heapless::Vec` on `embassy-executor` (`platform-std`) (`async` feature). |

```sh
cargo run -p ccsds-aos-rs --example transferring_a_packet_over_a_virtual_channel
cargo run -p ccsds-aos-rs --features async --example transfer_frame_udp_tokio
cargo run -p ccsds-aos-rs --features async --example transfer_frame_channel_embassy
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
