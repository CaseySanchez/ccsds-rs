# ccsds-epp-rs

Implements the [CCSDS 133.1-B-3 Encapsulation Packet Protocol](https://ccsds.org/publications/bluebooks/entry/3261/) standard.

## Dependencies

None. CCSDS 133.1-B-3 references CCSDS 132.0-B-2, 232.0-B-3, 732.0-B-3, and 732.1-B-1 normatively (1.7 [1], [2], [3], [5]). Those crates depend on this crate instead.

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the Encapsulation and De-encapsulation functions (4.2, 4.3) and the service access point (2.3). |
| [service](./src/service/) | Implements the ENCAPSULATION.request and ENCAPSULATION.indication primitives (3.3) and the service providers at the sending end (4.2) and the receiving end (4.3). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the Encapsulation Packet (4.1). |
| [service_data_unit](./src/service_data_unit/) | Implements the Data Unit (3.2.1). |

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncSendingEnd` and `AsyncReceivingEnd`, which call the sync providers and await the underlying Space Data Link Protocol through the `ccsds-io-rs` traits. |

With `async`, the underlying Space Data Link Protocol implements `Deliver<(&'a [u8], &'a SpaceDataLinkProtocolChannel)>`, receiving each Encapsulation Packet with the channel named by its ENCAPSULATION.request, and `Receive` with `Item<'b> = (&'b [u8], SpaceDataLinkProtocolChannel)`, returning each Encapsulation Packet with the channel it arrived on. Spawning a wrapper as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The service providers are sans-I/O. Each method takes a primitive, or octets received from the space data link protocol, and returns the output for the caller to deliver.

Data units are read-only and mutable views over caller-supplied buffers. `new` checks only the buffer length, and `validate` checks the field values that the document constrains. Subfield accessors return views.

| Name | Description |
| --- | --- |
| [sending_end](./examples/sending_end.rs) | Encapsulates an ENCAPSULATION.request into an Encapsulation Packet with the sending end. |
| [receiving_end](./examples/receiving_end.rs) | De-encapsulates a received Encapsulation Packet into an ENCAPSULATION.indication and discards an Encapsulation Idle Packet with the receiving end. |
| [encapsulation_packet_udp_tokio](./examples/encapsulation_packet_udp_tokio.rs) | The async sending and receiving ends over two `ccsds-io-rs` `tokio-udp` `UdpLink`s on loopback, one Encapsulation Packet per datagram, on a tokio current-thread runtime (`async` feature). |
| [encapsulation_packet_stream_tokio](./examples/encapsulation_packet_stream_tokio.rs) | The async sending and receiving ends over a tokio duplex stream, framed by `EncapsulationPacketFraming`, through the `ccsds-io-rs` `stream` feature and `embedded-io-adapters` (`async` feature). |

The async examples carry one space data link protocol channel over each lower layer, which carries octets alone, through an adapter that pairs each Encapsulation Packet with that channel.

```sh
cargo run -p ccsds-epp-rs --example sending_end
cargo run -p ccsds-epp-rs --example receiving_end
cargo run -p ccsds-epp-rs --features async --example encapsulation_packet_udp_tokio
cargo run -p ccsds-epp-rs --features async --example encapsulation_packet_stream_tokio
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
