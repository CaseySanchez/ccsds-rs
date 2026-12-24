# ccsds-spp-rs

Implements the [CCSDS 133.0-B-2 Space Packet Protocol](https://ccsds.org/publications/bluebooks/entry/3264/) standard.

## Dependencies

None. CCSDS 133.0-B-2 references CCSDS 301.0-B-4 Time Code Formats normatively (1.7 [3]); the Time Code Field is handled as octets of a caller-supplied length, so [ccsds-time-code-rs](../ccsds-time-code-rs/) is not a dependency.

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the Packet Assembly, Packet Transfer, Packet Reception, and Packet Extraction functions (4.2, 4.3). |
| [service](./src/service/) | Implements the Packet Service (3.3) and Octet String Service (3.4) primitives and the sending end and receiving end service providers. |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the Space Packet (4.1). |
| [service_data_unit](./src/service_data_unit/) | Implements the Octet String (3.2.3). |

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncSendingEnd` and `AsyncReceivingEnd`, which call the sync providers and await the underlying subnetwork through the `ccsds-io-rs` traits. |

With `async`, the underlying subnetwork implements `Deliver<&[u8]>` and `Receive` with an `Item<'b>` implementing `ReceivedOctets<'b>` (`&'b [u8]` or `&'b mut [u8]`) from `ccsds-io-rs`. Spawning a wrapper as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`). Over a byte stream, `SpacePacketFraming` delimits Space Packets for the `ccsds-io-rs` `StreamReceive`.

## Examples

The service providers are sans-I/O. Each method takes a primitive or a received Space Packet and returns the output for the caller to pass on, so the caller chooses how buffers are allocated and how data reaches the underlying subnetwork and the user (direct calls, queues, channels, interrupts, or an async executor). The sending end and receiving end are independent and may run in separate systems.

Space Packets are raw octets. Write them through the mutable views (`SpacePacketMut`, `PacketPrimaryHeaderMut`, ...) and read them through the read-only views (`SpacePacket`, `PacketPrimaryHeader`, ...). Each view exposes only the fields it directly contains; reach a subfield through its parent (e.g., `space_packet.packet_primary_header().packet_identification()`). The views are in [protocol_data_unit](./src/protocol_data_unit/).

| Name | Description |
| --- | --- |
| [octet_string_service](./examples/octet_string_service.rs) | Assembles an OCTET_STRING.request into a Space Packet with the sending end and reads it through `SpacePacket`. |
| [packet_service](./examples/packet_service.rs) | Writes a Space Packet through `SpacePacketMut` and passes it as a PACKET.request through the sending end. |
| [receiving_end](./examples/receiving_end.rs) | Routes received Space Packets by APID through the receiving end into a PACKET.indication and an OCTET_STRING.indication. |
| [space_packet_channel_embassy](./examples/space_packet_channel_embassy.rs) | The async sending and receiving ends over a `ccsds-io-rs` `embassy-channel` channel of `heapless::Vec` on `embassy-executor` (`platform-std`) (`async` feature). |
| [space_packet_stream_tokio](./examples/space_packet_stream_tokio.rs) | The async sending and receiving ends over a tokio duplex stream, framed by `SpacePacketFraming`, through the `ccsds-io-rs` `stream` feature and `embedded-io-adapters` (`async` feature). |

```sh
cargo run -p ccsds-spp-rs --example octet_string_service
cargo run -p ccsds-spp-rs --example packet_service
cargo run -p ccsds-spp-rs --example receiving_end
cargo run -p ccsds-spp-rs --features async --example space_packet_channel_embassy
cargo run -p ccsds-spp-rs --features async --example space_packet_stream_tokio
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
