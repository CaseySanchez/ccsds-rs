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

With `async`, the underlying subnetwork implements `Deliver<&[u8]>` and `Receive` with `Item<'b> = &'b [u8]` from `ccsds-io-rs`. Spawning a wrapper as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`). Over a byte stream, `SpacePacketFraming` delimits Space Packets for the `ccsds-io-rs` `StreamReceive`.

## Async Examples

| Name | Description |
| --- | --- |
| [space_packet_channel_embassy](./examples/space_packet_channel_embassy.rs) | The async sending and receiving ends over a `ccsds-io-rs` `embassy-channel` channel of `heapless::Vec` on `embassy-executor` (`platform-std`). |
| [space_packet_stream_tokio](./examples/space_packet_stream_tokio.rs) | The async sending and receiving ends over a tokio duplex stream, framed by `SpacePacketFraming`, through the `ccsds-io-rs` `stream` feature and `embedded-io-adapters`. |

```sh
cargo run -p ccsds-spp-rs --features async --example space_packet_channel_embassy
cargo run -p ccsds-spp-rs --features async --example space_packet_stream_tokio
```

## Examples

The service providers are sans-I/O. Each method takes a primitive or a received Space Packet and returns the output for the caller to pass on, so the caller chooses how buffers are allocated and how data reaches the underlying subnetwork and the user (direct calls, queues, channels, interrupts, or an async executor). The sending end and receiving end are independent and may run in separate systems.

Space Packets are raw octets. Write them through the mutable views (`SpacePacketMut`, `PacketPrimaryHeaderMut`, ...) and read them through the read-only views (`SpacePacket`, `PacketPrimaryHeader`, ...). Each view exposes only the fields it directly contains; reach a subfield through its parent (e.g., `space_packet.packet_primary_header().packet_identification()`). The views are in [protocol_data_unit](./src/protocol_data_unit/).

### Sending End: Octet String Service

The sending end assembles each OCTET_STRING.request into a Space Packet in a raw buffer the caller supplies and returns a `SpacePacket` view of it.

```rust
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;
use ccsds_spp_rs::service::octet_string_service::octet_string_request::PacketType;
use ccsds_spp_rs::service::octet_string_service::octet_string_request::SecondaryHeaderIndicator;
use ccsds_spp_rs::service::sending_end::sending_end::OctetStringRequest;
use ccsds_spp_rs::service::sending_end::sending_end::PacketAssemblyFunction;
use ccsds_spp_rs::service::sending_end::sending_end::PacketTransferFunction;
use ccsds_spp_rs::service::sending_end::sending_end::SendingEnd;

// One Packet Assembly Function per APID served by the Octet String Service.
let mut packet_assembly_functions = match PacketAssemblyFunction::new(0x124, 1024, 0) {
    Ok(packet_assembly_function) => [packet_assembly_function],
    Err(packet_assembly_function_error) => panic!("invalid packet assembly function: {:?}", packet_assembly_function_error),
};

let packet_transfer_function = match PacketTransferFunction::new(1024) {
    Ok(packet_transfer_function) => packet_transfer_function,
    Err(packet_transfer_function_error) => panic!("invalid packet transfer function: {:?}", packet_transfer_function_error),
};

let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function);

// OCTET_STRING.request
let octet_string = [0xDE, 0xAD, 0xBE, 0xEF];

let octet_string_request = match OctetStringRequest::new(octet_string.as_slice(), 0x124, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None) {
    Ok(octet_string_request) => octet_string_request,
    Err(octet_string_service_error) => panic!("invalid octet string request: {:?}", octet_string_service_error),
};

// The Space Packet is assembled into a raw buffer the caller supplies and returned as a `SpacePacket` view of it.
let mut buffer = [0u8; 1024];

let space_packet = match sending_end.octet_string_request(&octet_string_request, &mut buffer) {
    Ok(space_packet) => space_packet,
    Err(sending_end_error) => panic!("octet string request failed: {:?}", sending_end_error),
};

let packet_primary_header = space_packet.packet_primary_header();
let packet_identification = packet_primary_header.packet_identification();
let packet_sequence_control = packet_primary_header.packet_sequence_control();

assert_eq!(packet_identification.application_process_identifier(), 0x124);
assert_eq!(packet_identification.packet_type(), PacketType::Telemetry);
assert_eq!(packet_sequence_control.sequence_flags(), SequenceFlags::Unsegmented);
assert_eq!(packet_sequence_control.packet_sequence_count_or_packet_name(), 0);
assert_eq!(space_packet.packet_data_field().buffer(), &octet_string);

// Pass the raw octets `space_packet.buffer()` to the underlying subnetwork.
assert_eq!(space_packet.buffer().len(), 10);
```

### Sending End: Packet Service

The user writes a complete Space Packet into a raw buffer through `SpacePacketMut`. The sending end checks each PACKET.request with the Packet Transfer Function and returns it, without copying, for the caller to pass to the underlying subnetwork.

```rust
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::PacketVersionNumber;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;
use ccsds_spp_rs::protocol_data_unit::space_packet::space_packet_mut::SpacePacketMut;
use ccsds_spp_rs::service::sending_end::sending_end::PacketRequest;
use ccsds_spp_rs::service::sending_end::sending_end::PacketTransferFunction;
use ccsds_spp_rs::service::sending_end::sending_end::SendingEnd;

// CCSDS 133.0-B-2 - 3.3.2.4 QoS Requirement
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QualityOfServiceRequirement {
    Expedited,
}

let packet_transfer_function = match PacketTransferFunction::new(1024) {
    Ok(packet_transfer_function) => packet_transfer_function,
    Err(packet_transfer_function_error) => panic!("invalid packet transfer function: {:?}", packet_transfer_function_error),
};

// The Packet Service uses no Packet Assembly Functions.
let mut sending_end = SendingEnd::new(&mut [], packet_transfer_function);

// The user writes a complete Space Packet into a raw buffer through the `SpacePacketMut` view.
let user_data = [0xCA, 0xFE];
let mut buffer = [0u8; PACKET_PRIMARY_HEADER_LENGTH + 2];

let mut space_packet = match SpacePacketMut::new(&mut buffer) {
    Ok(space_packet) => space_packet,
    Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
};

let mut packet_primary_header = space_packet.packet_primary_header_mut();

if let Err(packet_primary_header_error) = packet_primary_header.set_packet_version_number(PacketVersionNumber::Version1) {
    panic!("invalid packet version number: {:?}", packet_primary_header_error);
}

let mut packet_identification = packet_primary_header.packet_identification_mut();

packet_identification.set_packet_type(PacketType::Telemetry);
packet_identification.set_secondary_header_flag(SecondaryHeaderFlag::Absent);

if let Err(packet_identification_error) = packet_identification.set_application_process_identifier(0x123) {
    panic!("invalid application process identifier: {:?}", packet_identification_error);
}

let mut packet_sequence_control = packet_primary_header.packet_sequence_control_mut();

packet_sequence_control.set_sequence_flags(SequenceFlags::Unsegmented);

if let Err(packet_sequence_control_error) = packet_sequence_control.set_packet_sequence_count_or_packet_name(0) {
    panic!("invalid packet sequence count: {:?}", packet_sequence_control_error);
}

// The Packet Data Length is one fewer than the number of octets in the Packet Data Field (CCSDS 133.0-B-2 - 4.1.3.5.2).
packet_primary_header.set_packet_data_length(1);

match space_packet.packet_data_field_mut().user_data_field_mut(SecondaryHeaderFlag::Absent, 0, 0) {
    Ok(Some(mut user_data_field)) => user_data_field.buffer_mut().copy_from_slice(&user_data),
    Ok(None) => panic!("missing user data field"),
    Err(packet_data_field_error) => panic!("invalid user data field: {:?}", packet_data_field_error),
}

// PACKET.request: `new` validates the raw octets through the `SpacePacket` view.
let packet_request = match PacketRequest::new(buffer.as_slice(), 0x123, Some(QualityOfServiceRequirement::Expedited)) {
    Ok(packet_request) => packet_request,
    Err(packet_service_error) => panic!("invalid packet request: {:?}", packet_service_error),
};

// The request is returned unchanged once the Packet Transfer Function accepts it.
let packet_request = match sending_end.packet_request(packet_request) {
    Ok(packet_request) => packet_request,
    Err(sending_end_error) => panic!("packet request failed: {:?}", sending_end_error),
};

// Pass the raw octets `packet_request.space_packet` to the underlying subnetwork at `packet_request.quality_of_service_requirement`.
assert_eq!(packet_request.space_packet, &[0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xCA, 0xFE]);
assert_eq!(packet_request.quality_of_service_requirement, Some(QualityOfServiceRequirement::Expedited));
```

### Receiving End

The receiving end routes the raw octets of each Space Packet received from the underlying subnetwork by APID and returns a PACKET.indication or an OCTET_STRING.indication that borrows from them. The user reads a PACKET.indication through `SpacePacket`.

```rust
use ccsds_spp_rs::protocol_data_unit::space_packet::space_packet::SpacePacket;
use ccsds_spp_rs::service::receiving_end::receiving_end::Indication;
use ccsds_spp_rs::service::receiving_end::receiving_end::PacketExtractionFunction;
use ccsds_spp_rs::service::receiving_end::receiving_end::PacketReceptionFunction;
use ccsds_spp_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_spp_rs::service::receiving_end::receiving_end::ServiceAccessPoint;

// APID 0x123 is served by the Packet Service and APID 0x124 by the Octet String Service.
let service_access_points = [
    ServiceAccessPoint::PacketService { application_process_identifier: 0x123 },
    ServiceAccessPoint::OctetStringService { application_process_identifier: 0x124 },
];

// One Packet Extraction Function per APID served by the Octet String Service, generating the Data Loss Indicator.
let mut packet_extraction_functions = match PacketExtractionFunction::new(0x124, true) {
    Ok(packet_extraction_function) => [packet_extraction_function],
    Err(packet_extraction_function_error) => panic!("invalid packet extraction function: {:?}", packet_extraction_function_error),
};

let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&service_access_points), &mut packet_extraction_functions);

// Raw octets of the Space Packets received from the underlying subnetwork.
let space_packets: [&[u8]; 2] = [
    &[0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xCA, 0xFE],
    &[0x01, 0x24, 0xC0, 0x00, 0x00, 0x03, 0xDE, 0xAD, 0xBE, 0xEF],
];

for space_packet in space_packets {
    // Each indication borrows from the received octets.
    match receiving_end.receive(space_packet) {
        Ok(Indication::PacketIndication(packet_indication)) => {
            // PACKET.indication carries the raw octets of the Space Packet. The user reads them through the `SpacePacket` view.
            let space_packet = match SpacePacket::new(packet_indication.space_packet) {
                Ok(space_packet) => space_packet,
                Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
            };

            let packet_primary_header = space_packet.packet_primary_header();
            let secondary_header_flag = packet_primary_header.packet_identification().secondary_header_flag();

            let user_data_field = match space_packet.packet_data_field().user_data_field(secondary_header_flag, 0, 0) {
                Ok(Some(user_data_field)) => user_data_field,
                Ok(None) => panic!("missing user data field"),
                Err(packet_data_field_error) => panic!("invalid user data field: {:?}", packet_data_field_error),
            };

            assert_eq!(packet_indication.application_process_identifier, 0x123);
            assert_eq!(packet_primary_header.packet_sequence_control().packet_sequence_count_or_packet_name(), 0);
            assert_eq!(user_data_field.buffer(), &[0xCA, 0xFE]);
        },
        Ok(Indication::OctetStringIndication(octet_string_indication)) => {
            // OCTET_STRING.indication carries the Packet Data Field of the Space Packet.
            assert_eq!(octet_string_indication.application_process_identifier, 0x124);
            assert_eq!(octet_string_indication.octet_string, &[0xDE, 0xAD, 0xBE, 0xEF]);
        },
        Err(receiving_end_error) => panic!("packet reception failed: {:?}", receiving_end_error),
    }
}
```
