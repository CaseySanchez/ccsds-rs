# ccsds-tm-rs

Implements the [CCSDS 132.0-B-3 TM Space Data Link Protocol](https://ccsds.org/publications/bluebooks/entry/3274/) standard.

## Dependencies

Each crate below implements a document that CCSDS 132.0-B-3 references normatively (1.7 References).

| Crate | Reference |
| --- | --- |
| [ccsds-spp-rs](../ccsds-spp-rs/) | [8] CCSDS 133.0-B-2 Space Packet Protocol |
| [ccsds-epp-rs](../ccsds-epp-rs/) | [9] CCSDS 133.1-B-3 Encapsulation Packet Protocol |
| [ccsds-sdls-rs](../ccsds-sdls-rs/) | [10] CCSDS 355.0-B-1 Space Data Link Security Protocol, [11] CCSDS 355.1-B-1 Space Data Link Security Protocol - Extended Procedures |

Reference [10] cites CCSDS 355.0-B-1; `ccsds-sdls-rs` implements CCSDS 355.0-B-2.

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the protocol procedures at the sending end (4.2) and the receiving end (4.3), and the managed parameters (5). |
| [service](./src/service/) | Implements the service primitives (3.3 through 3.10) and the service providers at the sending end (4.2) and the receiving end (4.3). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the TM Transfer Frame (4.1). |
| [service_data_unit](./src/service_data_unit/) | Implements the Packet, VCA_SDU, FSH_SDU, and OCF_SDU (3.2). |

## Conventions

- Poll each `ChannelCodingRequests` and `ReceivingEndIndications` until it returns `None`. Dropping one earlier discards the outputs it has not returned.
- Call `SendingEnd::release` when a Transfer Frame must be released before the Packets supplied so far fill it, or when an OID Transfer Frame is required.

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncSendingEnd` and `AsyncReceivingEnd`, which call the service providers and await the Channel Coding Sublayer and the users through the `ccsds-io-rs` traits. |

With `async`:

- The Channel Coding Sublayer at the sending end implements `Deliver<ChannelCodingRequest<'a>>`; at the receiving end it implements `Receive` with `Item<'b> = &'b mut [u8]`. The service users implement `Deliver<Indication<'a>>`.
- A Transfer Frame that the Channel Coding Sublayer rejects returns `LowerError`, and the Transfer Frames not yet delivered from that request are discarded.
- Methods that return no output (the FSH and OCF requests) have no async counterpart; call them through `sending_end_mut()` or `receiving_end_mut()`.
- Neither end has timers or more than one input, so neither has `run`.
- Spawning a wrapper as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The service providers are sans-I/O. Each method takes a primitive, or Transfer Frames received from the channel coding sublayer, and returns the outputs for the caller to deliver. A provider is assembled from one instance of each protocol function per channel, and the caller supplies every pool and buffer.

### Transferring a Packet over a Virtual Channel

Both ends share the managed parameters. The sending end fills the Transfer Frame Data Field with Packets and returns a Transfer Frame when the field is full or when it is released. The receiving end extracts the Packets and discards the Idle Packet that fills the remainder.

```rust
use ccsds_tm_rs::function::NoSpaceDataLinkSecurity;
use ccsds_tm_rs::function::SpacePacketAndEncapsulationPacket;
use ccsds_tm_rs::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use ccsds_tm_rs::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use ccsds_tm_rs::function::managed_parameters::DataFieldContent;
use ccsds_tm_rs::function::managed_parameters::IdlePacket;
use ccsds_tm_rs::function::managed_parameters::MasterChannelManagedParameters;
use ccsds_tm_rs::function::managed_parameters::PacketTransferManagedParameters;
use ccsds_tm_rs::function::managed_parameters::PhysicalChannelManagedParameters;
use ccsds_tm_rs::function::managed_parameters::VirtualChannelManagedParameters;
use ccsds_tm_rs::function::master_channel_generation_function::master_channel_generation_function::MasterChannelGenerationFunction;
use ccsds_tm_rs::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
use ccsds_tm_rs::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
use ccsds_tm_rs::function::packet_processing_function::packet_processing_function::PacketProcessingFunction;
use ccsds_tm_rs::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use ccsds_tm_rs::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use ccsds_tm_rs::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
use ccsds_tm_rs::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use ccsds_tm_rs::service::GlobalVirtualChannelIdentifier;
use ccsds_tm_rs::service::MasterChannelIdentifier;
use ccsds_tm_rs::service::receiving_end::Indication;
use ccsds_tm_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_tm_rs::service::sending_end::sending_end::SendingEnd;
use ccsds_tm_rs::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

// Managed parameters: 32-octet Transfer Frames on spacecraft 1, whose Virtual Channel 0 carries Space Packets.
let physical_channel = PhysicalChannelManagedParameters {
    physical_channel_name: "example",
    transfer_frame_length: 32,
    transfer_frame_version_number: 0,
    valid_spacecraft_identifiers: &[1],
    presence_of_frame_error_control: true,
};

let master_channel = MasterChannelManagedParameters {
    spacecraft_identifier: 1,
    valid_virtual_channel_identifiers: &[0],
    master_channel_frame_secondary_header_length: None,
    presence_of_master_channel_operational_control_field: false,
};

let packet_transfer = PacketTransferManagedParameters {
    valid_packet_version_numbers: &[0],
    maximum_packet_length: 64,
    incomplete_packets_required: false,
    idle_packet: IdlePacket::SpacePacket,
};

let virtual_channel = VirtualChannelManagedParameters {
    spacecraft_identifier: 1,
    virtual_channel_identifier: 0,
    data_field_content: DataFieldContent::Packets(packet_transfer),
    virtual_channel_frame_secondary_header_length: None,
    presence_of_virtual_channel_operational_control_field: false,
    space_data_link_security: None,
};

let master_channel_identifier = match MasterChannelIdentifier::new(0, 1) {
    Ok(master_channel_identifier) => master_channel_identifier,
    Err(service_error) => panic!("invalid master channel identifier: {:?}", service_error),
};

let global_virtual_channel_identifier = match GlobalVirtualChannelIdentifier::new(master_channel_identifier, 0) {
    Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
    Err(service_error) => panic!("invalid global virtual channel identifier: {:?}", service_error),
};

// Sending end. The packet buffer is the length of the Transfer Frame Data Field: 32 octets less the 6-octet primary header and the 2-octet Frame Error Control Field.
let mut packet_processing_buffer = [0u8; 24];
let mut virtual_channel_generation_buffer = [0u8; 32];
let mut master_channel_generation_buffer = [0u8; 32];
let mut all_frames_generation_buffer = [0u8; 32];

let packet_processing_function = match PacketProcessingFunction::new(global_virtual_channel_identifier, packet_transfer, &mut packet_processing_buffer) {
    Ok(packet_processing_function) => packet_processing_function,
    Err(packet_processing_function_error) => panic!("invalid packet processing function: {:?}", packet_processing_function_error),
};

let virtual_channel_generation_function = match VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channel, NoSpaceDataLinkSecurity, &mut virtual_channel_generation_buffer) {
    Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
    Err(virtual_channel_generation_function_error) => panic!("invalid virtual channel generation function: {:?}", virtual_channel_generation_function_error),
};

let virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(physical_channel, master_channel, None, &mut []) {
    Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
    Err(virtual_channel_multiplexing_function_error) => panic!("invalid virtual channel multiplexing function: {:?}", virtual_channel_multiplexing_function_error),
};

let master_channel_generation_function = match MasterChannelGenerationFunction::new(physical_channel, master_channel, &mut master_channel_generation_buffer) {
    Ok(master_channel_generation_function) => master_channel_generation_function,
    Err(master_channel_generation_function_error) => panic!("invalid master channel generation function: {:?}", master_channel_generation_function_error),
};

let all_frames_generation_function = match AllFramesGenerationFunction::new(physical_channel, &mut all_frames_generation_buffer) {
    Ok(all_frames_generation_function) => all_frames_generation_function,
    Err(all_frames_generation_function_error) => panic!("invalid all frames generation function: {:?}", all_frames_generation_function_error),
};

let mut packet_processing_functions = [packet_processing_function];
let mut virtual_channel_generation_functions = [virtual_channel_generation_function];
let mut virtual_channel_multiplexing_functions = [virtual_channel_multiplexing_function];
let mut master_channel_generation_functions = [master_channel_generation_function];
let mut sending_end = SendingEnd::new(&mut packet_processing_functions, &mut virtual_channel_generation_functions, &mut virtual_channel_multiplexing_functions, &mut master_channel_generation_functions, None, all_frames_generation_function);

// Receiving end.
let mut packet_extraction_buffer = [0u8; 64];

let all_frames_reception_function = match AllFramesReceptionFunction::new(physical_channel) {
    Ok(all_frames_reception_function) => all_frames_reception_function,
    Err(all_frames_reception_function_error) => panic!("invalid all frames reception function: {:?}", all_frames_reception_function_error),
};

let master_channel_reception_function = match MasterChannelReceptionFunction::new(physical_channel, master_channel) {
    Ok(master_channel_reception_function) => master_channel_reception_function,
    Err(master_channel_reception_function_error) => panic!("invalid master channel reception function: {:?}", master_channel_reception_function_error),
};

let virtual_channel_demultiplexing_function = match VirtualChannelDemultiplexingFunction::new(master_channel, &mut []) {
    Ok(virtual_channel_demultiplexing_function) => virtual_channel_demultiplexing_function,
    Err(virtual_channel_demultiplexing_function_error) => panic!("invalid virtual channel demultiplexing function: {:?}", virtual_channel_demultiplexing_function_error),
};

let virtual_channel_reception_function = match VirtualChannelReceptionFunction::new(physical_channel, master_channel, virtual_channel, NoSpaceDataLinkSecurity) {
    Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
    Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
};

let packet_extraction_function = match PacketExtractionFunction::new(global_virtual_channel_identifier, packet_transfer, SpacePacketAndEncapsulationPacket, &mut packet_extraction_buffer) {
    Ok(packet_extraction_function) => packet_extraction_function,
    Err(packet_extraction_function_error) => panic!("invalid packet extraction function: {:?}", packet_extraction_function_error),
};

let mut master_channel_reception_functions = [master_channel_reception_function];
let mut virtual_channel_demultiplexing_functions = [virtual_channel_demultiplexing_function];
let mut virtual_channel_reception_functions = [virtual_channel_reception_function];
let mut packet_extraction_functions = [packet_extraction_function];
let mut receiving_end = ReceivingEnd::new(all_frames_reception_function, None, &mut master_channel_reception_functions, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut packet_extraction_functions);

// VCP.request
let space_packet = [0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB];
let virtual_channel_packet_request = VirtualChannelPacketRequest {
    packet: &space_packet,
    global_virtual_channel_identifier,
    packet_version_number: 0,
};

// The Packet does not fill a Transfer Frame, so polling returns no output.
let mut channel_coding_requests = match sending_end.virtual_channel_packet_request(&virtual_channel_packet_request) {
    Ok(channel_coding_requests) => channel_coding_requests,
    Err(sending_end_error) => panic!("virtual channel packet request failed: {:?}", sending_end_error),
};

assert!(matches!(channel_coding_requests.poll(), Ok(None)));

drop(channel_coding_requests);

// Release the Transfer Frame. Pass each Transfer Frame to the channel coding sublayer.
let mut transfer_frame = [0u8; 32];
let mut channel_coding_requests = sending_end.release();

loop {
    match channel_coding_requests.poll() {
        Ok(Some(channel_coding_request)) => transfer_frame.copy_from_slice(channel_coding_request.transfer_frame),
        Ok(None) => break,
        Err(sending_end_error) => panic!("release failed: {:?}", sending_end_error),
    }
}

// VCP.indication
let mut packets = 0;

let mut receiving_end_indications = match receiving_end.receive(&mut transfer_frame) {
    Ok(receiving_end_indications) => receiving_end_indications,
    Err(receiving_end_error) => panic!("transfer frame reception failed: {:?}", receiving_end_error),
};

loop {
    match receiving_end_indications.poll() {
        Ok(Some(Indication::VirtualChannelPacketIndication(virtual_channel_packet_indication))) => {
            assert_eq!(virtual_channel_packet_indication.packet, &space_packet);
            assert_eq!(virtual_channel_packet_indication.global_virtual_channel_identifier, global_virtual_channel_identifier);

            packets += 1;
        },
        Ok(Some(_)) => (),
        Ok(None) => break,
        Err(receiving_end_error) => panic!("transfer frame reception failed: {:?}", receiving_end_error),
    }
}

assert_eq!(packets, 1);
```
