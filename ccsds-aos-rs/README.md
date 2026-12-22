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

- The Channel Coding Sublayer at the sending end implements `Deliver<ChannelCodingRequest<'a>>`; at the receiving end it implements `Receive` with `Item<'b> = &'b mut [u8]`. The service users implement `Deliver<Indication<'a>>`.
- A Transfer Frame that the Channel Coding Sublayer rejects returns `LowerError`, and the Transfer Frames not yet delivered from that request are discarded.
- Methods that return no output (the Insert and OCF requests and `frame_loss_signal`) have no async counterpart; call them through `sending_end_mut()` or `receiving_end_mut()`.
- Neither end has timers or more than one input, so neither has `run`.
- Spawning a wrapper as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The service providers are sans-I/O. Each method takes a primitive, or Transfer Frames received from the channel coding sublayer, and returns the outputs for the caller to deliver. A provider is assembled from one instance of each protocol function per channel, and the caller supplies every pool and buffer.

### Transferring a Packet over a Virtual Channel

Both ends share the managed parameters. The sending end fills the M_PDU Packet Zone with Packets and returns a Transfer Frame when the zone is full or when it is released. The receiving end extracts the Packets and discards the Idle Packet that fills the remainder.

```rust
use ccsds_aos_rs::function::NoSpaceDataLinkSecurity;
use ccsds_aos_rs::function::SpacePacketAndEncapsulationPacket;
use ccsds_aos_rs::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use ccsds_aos_rs::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use ccsds_aos_rs::function::managed_parameters::DataFieldContent;
use ccsds_aos_rs::function::managed_parameters::IdlePacket;
use ccsds_aos_rs::function::managed_parameters::MasterChannelManagedParameters;
use ccsds_aos_rs::function::managed_parameters::PacketTransferManagedParameters;
use ccsds_aos_rs::function::managed_parameters::PhysicalChannelManagedParameters;
use ccsds_aos_rs::function::managed_parameters::VirtualChannelManagedParameters;
use ccsds_aos_rs::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
use ccsds_aos_rs::function::packet_processing_function::packet_processing_function::PacketProcessingFunction;
use ccsds_aos_rs::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use ccsds_aos_rs::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use ccsds_aos_rs::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
use ccsds_aos_rs::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use ccsds_aos_rs::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag;
use ccsds_aos_rs::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag;
use ccsds_aos_rs::service::GlobalVirtualChannelIdentifier;
use ccsds_aos_rs::service::MasterChannelIdentifier;
use ccsds_aos_rs::service::receiving_end::Indication;
use ccsds_aos_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_aos_rs::service::sending_end::sending_end::SendingEnd;
use ccsds_aos_rs::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

// Managed parameters: 32-octet Transfer Frames on spacecraft 1, whose Virtual Channel 0 carries Space Packets.
let idle_pattern = [0x55, 0xAA];

let physical_channel = PhysicalChannelManagedParameters {
    physical_channel_name: "example",
    transfer_frame_length: 32,
    transfer_frame_version_number: 1,
    valid_spacecraft_identifiers: &[1],
    presence_of_frame_header_error_control: false,
    presence_of_insert_zone: false,
    insert_zone_length: 0,
    presence_of_frame_error_control: true,
};

let master_channel = MasterChannelManagedParameters {
    spacecraft_identifier: 1,
    valid_virtual_channel_identifiers: &[0],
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
    data_field_content: DataFieldContent::MultiplexingProtocolDataUnit {
        packet_transfer,
        idle_pattern: &idle_pattern,
    },
    presence_of_virtual_channel_operational_control_field: false,
    space_data_link_security: None,
};

let master_channel_identifier = match MasterChannelIdentifier::new(1, 1) {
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
let mut all_frames_generation_buffer = [0u8; 32];

let packet_processing_function = match PacketProcessingFunction::new(global_virtual_channel_identifier, packet_transfer, &idle_pattern, &mut packet_processing_buffer) {
    Ok(packet_processing_function) => packet_processing_function,
    Err(packet_processing_function_error) => panic!("invalid packet processing function: {:?}", packet_processing_function_error),
};

let virtual_channel_generation_function = match VirtualChannelGenerationFunction::new(physical_channel, master_channel, virtual_channel, ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut virtual_channel_generation_buffer) {
    Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
    Err(virtual_channel_generation_function_error) => panic!("invalid virtual channel generation function: {:?}", virtual_channel_generation_function_error),
};

let virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(physical_channel, master_channel, false, &mut []) {
    Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
    Err(virtual_channel_multiplexing_function_error) => panic!("invalid virtual channel multiplexing function: {:?}", virtual_channel_multiplexing_function_error),
};

let all_frames_generation_function = match AllFramesGenerationFunction::new(physical_channel, &mut all_frames_generation_buffer) {
    Ok(all_frames_generation_function) => all_frames_generation_function,
    Err(all_frames_generation_function_error) => panic!("invalid all frames generation function: {:?}", all_frames_generation_function_error),
};

let mut packet_processing_functions = [packet_processing_function];
let mut virtual_channel_generation_functions = [virtual_channel_generation_function];
let mut virtual_channel_multiplexing_functions = [virtual_channel_multiplexing_function];

let mut sending_end = match SendingEnd::new(&mut packet_processing_functions, &mut [], &mut virtual_channel_generation_functions, &mut virtual_channel_multiplexing_functions, None, all_frames_generation_function, &[], &[]) {
    Ok(sending_end) => sending_end,
    Err(sending_end_error) => panic!("invalid sending end: {:?}", sending_end_error),
};

// Receiving end.
let mut packet_extraction_buffer = [0u8; 64];

let all_frames_reception_function = match AllFramesReceptionFunction::new(physical_channel) {
    Ok(all_frames_reception_function) => all_frames_reception_function,
    Err(all_frames_reception_function_error) => panic!("invalid all frames reception function: {:?}", all_frames_reception_function_error),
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

let mut virtual_channel_demultiplexing_functions = [virtual_channel_demultiplexing_function];
let mut virtual_channel_reception_functions = [virtual_channel_reception_function];
let mut packet_extraction_functions = [packet_extraction_function];

let mut receiving_end = match ReceivingEnd::new(all_frames_reception_function, None, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut packet_extraction_functions, &mut []) {
    Ok(receiving_end) => receiving_end,
    Err(receiving_end_error) => panic!("invalid receiving end: {:?}", receiving_end_error),
};

// VCP.request
let space_packet = [0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB];
let virtual_channel_packet_request = VirtualChannelPacketRequest::new(&space_packet, global_virtual_channel_identifier, 0);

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
