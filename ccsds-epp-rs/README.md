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

### Sending End

```rust
use ccsds_epp_rs::function::encapsulation_function::encapsulation_function::EncapsulationFunction;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
use ccsds_epp_rs::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
use ccsds_epp_rs::service::sending_end::sending_end::SendingEnd;

// Encapsulation Packets of 1 to 32 octets with a one-octet Packet Length field, for Encapsulation Protocol ID 2.
let encapsulation_function = match EncapsulationFunction::new(LengthOfLength::OneOctet, 1, 32, &[0b010], &[]) {
    Ok(encapsulation_function) => encapsulation_function,
    Err(encapsulation_function_error) => panic!("invalid encapsulation function: {:?}", encapsulation_function_error),
};

let sending_end = SendingEnd::new(encapsulation_function);

// ENCAPSULATION.request for space data link protocol channel 0x2A.
let data_unit = [0xDE, 0xAD, 0xBE, 0xEF];

let encapsulation_request = match EncapsulationRequest::new(data_unit.as_slice(), 0x2Au16, 0b010, None, None) {
    Ok(encapsulation_request) => encapsulation_request,
    Err(encapsulation_service_error) => panic!("invalid encapsulation request: {:?}", encapsulation_service_error),
};

let mut buffer = [0u8; 32];

let encapsulation_packet = match sending_end.encapsulation_request(&encapsulation_request, &mut buffer) {
    Ok(encapsulation_packet) => encapsulation_packet,
    Err(sending_end_error) => panic!("encapsulation request failed: {:?}", sending_end_error),
};

// Pass `encapsulation_packet.buffer()` to the space data link protocol.
assert_eq!(encapsulation_packet.buffer(), &[0xE9, 0x06, 0xDE, 0xAD, 0xBE, 0xEF]);
```

### Receiving End

```rust
use ccsds_epp_rs::function::ServiceAccessPoint;
use ccsds_epp_rs::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
use ccsds_epp_rs::service::receiving_end::receiving_end::ReceivingEnd;

let service_access_points = [ServiceAccessPoint {
    space_data_link_protocol_channel: 0x2Au16,
    encapsulation_protocol_identifier: 0b010,
    encapsulation_protocol_identifier_extension: None,
}];

let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&service_access_points));

// ENCAPSULATION.indication
match receiving_end.receive(&[0xE9, 0x06, 0xDE, 0xAD, 0xBE, 0xEF], 0x2A) {
    Ok(Some(encapsulation_indication)) => {
        assert_eq!(encapsulation_indication.data_unit, &[0xDE, 0xAD, 0xBE, 0xEF]);
        assert_eq!(encapsulation_indication.encapsulation_protocol_identifier, 0b010);
    },
    Ok(None) => panic!("idle packet"),
    Err(receiving_end_error) => panic!("encapsulation packet reception failed: {:?}", receiving_end_error),
}

// Encapsulation Idle Packets are discarded.
assert!(matches!(receiving_end.receive(&[0xE0], 0x2A), Ok(None)));
```
