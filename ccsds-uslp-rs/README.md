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

- The Channel Coding Sublayer at the sending end implements `Deliver<ChannelCodingRequest<'a>>`; at the receiving end it implements `Receive` with `Item<'b> = &'b mut [u8]`. The COP Management user implements `Deliver<CommunicationsOperationProcedureNotification<Parameters>>`, and the service users implement `Deliver<Indication<'a>>`.
- A Transfer Frame that the Channel Coding Sublayer rejects is reported to FOP-1 through `response(false)`, and the resulting notifications are delivered to the COP Management user; the lower-layer error is not returned. A rejected VCF or MCF request, which has no COP, returns `LowerError`.
- FOP-1 timers stay caller-implemented through `ccsds_cop1_rs::function::Timer`. The caller reports an expiration as `SendingEndInput::TimerExpired`, and the CLCW from the return link as `CommunicationsLinkControlWordReport`. `MasterChannelOperationalControlFieldRequest` and `InsertRequest` produce no output and are applied by `input` without an async method of their own; `Release` releases the pending Transfer Frame Data Fields.
- `run` receives each `SendingEndInput` with `Item<'b> = SendingEndInput<'b, &'b [u8], Parameters>`, applies it, delivers every output, and repeats until an error. The receiving end has one input and no `run`.
- Spawning `run` as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The service providers are sans-I/O. Each method takes a primitive, or data received from the channel coding sublayer, and returns the outputs for the caller to deliver. A provider is assembled from one instance of each protocol function per channel, and the caller supplies every pool and buffer.

### Transferring a Packet over a Virtual Channel

Both ends share the managed parameters. This Virtual Channel has no COP in effect. When a COP is in effect, also pass FOP-1 and FARM-1 of [ccsds-cop1-rs](../ccsds-cop1-rs/) to the Virtual Channel Generation and Reception Functions.

```rust
use ccsds_cop1_rs::function::Timer;
use ccsds_cop1_rs::service::ControlCommand;
use ccsds_uslp_rs::function::NoSpaceDataLinkSecurity;
use ccsds_uslp_rs::function::SpacePacketAndEncapsulationPacket;
use ccsds_uslp_rs::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use ccsds_uslp_rs::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use ccsds_uslp_rs::function::managed_parameters::CommunicationsOperationProcedureInEffect;
use ccsds_uslp_rs::function::managed_parameters::MasterChannelManagedParameters;
use ccsds_uslp_rs::function::managed_parameters::PacketTransferManagedParameters;
use ccsds_uslp_rs::function::managed_parameters::PhysicalChannelManagedParameters;
use ccsds_uslp_rs::function::managed_parameters::TransferFrameType;
use ccsds_uslp_rs::function::managed_parameters::VirtualChannelDataFieldContent;
use ccsds_uslp_rs::function::managed_parameters::VirtualChannelManagedParameters;
use ccsds_uslp_rs::function::master_channel_reception_function::master_channel_reception_function::MasterChannelReceptionFunction;
use ccsds_uslp_rs::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use ccsds_uslp_rs::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use ccsds_uslp_rs::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
use ccsds_uslp_rs::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
use ccsds_uslp_rs::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
use ccsds_uslp_rs::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use ccsds_uslp_rs::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;
use ccsds_uslp_rs::service::GlobalVirtualChannelIdentifier;
use ccsds_uslp_rs::service::MasterChannelIdentifier;
use ccsds_uslp_rs::service::ServiceType;
use ccsds_uslp_rs::service::UslpSpaceDataLinkProtocolParameters;
use ccsds_uslp_rs::service::receiving_end::Indication;
use ccsds_uslp_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_uslp_rs::service::sending_end::SendingEndOutput;
use ccsds_uslp_rs::service::sending_end::sending_end::SendingEnd;
use ccsds_uslp_rs::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Parameters;

// Control Commands are exchanged only when a COP is in effect.
impl UslpSpaceDataLinkProtocolParameters for Parameters {
    type ServiceDataUnitIdentifier = u32;
    type DirectiveIdentifier = u32;

    fn encode_control_command(_control_command: ControlCommand, _buffer: &mut [u8]) -> Option<usize> {
        None
    }

    fn decode_control_command(_buffer: &[u8]) -> Option<ControlCommand> {
        None
    }
}

// The timer of FOP-1, which is unused without a COP in effect.
struct NoTimer;

impl Timer for NoTimer {
    fn start(&mut self, _timer_initial_value: u32) {}

    fn cancel(&mut self) {}
}

// Managed parameters: variable-length Transfer Frames of up to 64 octets on spacecraft 0x1234, whose Virtual Channel 2 carries Space Packets.
let physical_channel = PhysicalChannelManagedParameters {
    physical_channel_name: "example",
    physical_channel_transfer_frame_type: TransferFrameType::VariableLength,
    transfer_frame_length: 64,
    transfer_frame_version_number: 0b1100,
    presence_of_insert_zone: false,
    insert_zone_length: 0,
    presence_of_frame_error_control: true,
    maximum_number_of_transfer_frames_given_to_the_coding_sublayer_as_a_single_data_unit: 1,
    maximum_value_of_the_repetitions_parameter_to_the_coding_sublayer: 1,
    only_idle_data_unified_space_data_link_protocol_identifier: 31,
    control_commands_unified_space_data_link_protocol_identifier: 1,
};

let master_channel = MasterChannelManagedParameters {
    master_channel_transfer_frame_type: TransferFrameType::VariableLength,
    spacecraft_identifier: 0x1234,
    source_or_destination_identifier: SourceOrDestinationIdentifier::Source,
    valid_virtual_channel_identifiers: &[2],
    inclusion_of_operational_control_field_required: false,
};

let virtual_channel = VirtualChannelManagedParameters {
    virtual_channel_transfer_frame_type: TransferFrameType::VariableLength,
    spacecraft_identifier: 0x1234,
    virtual_channel_identifier: 2,
    virtual_channel_count_length_for_sequence_control_quality_of_service: 1,
    virtual_channel_count_length_for_expedited_quality_of_service: 1,
    communications_operation_procedure_in_effect: CommunicationsOperationProcedureInEffect::None,
    truncated_transfer_frame_length: None,
    data_field_content: VirtualChannelDataFieldContent::Packets {
        packet_transfer: PacketTransferManagedParameters {
            valid_packet_version_numbers: &[0],
            maximum_packet_length: 48,
            incomplete_packets_required: false,
        },
        unified_space_data_link_protocol_identifier: 0,
    },
    inclusion_of_operational_control_field_allowed: false,
    inclusion_of_operational_control_field_required: false,
    repetitions_for_sequence_controlled_service: 1,
    repetitions_for_control_commands: 1,
    space_data_link_security: None,
};

let master_channels = [master_channel];
let virtual_channels = [virtual_channel];

let master_channel_identifier = match MasterChannelIdentifier::new(0b1100, 0x1234) {
    Ok(master_channel_identifier) => master_channel_identifier,
    Err(service_error) => panic!("invalid master channel identifier: {:?}", service_error),
};

let global_virtual_channel_identifier = match GlobalVirtualChannelIdentifier::new(master_channel_identifier, 2) {
    Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
    Err(service_error) => panic!("invalid global virtual channel identifier: {:?}", service_error),
};

// Sending end. The Virtual Channel Generation Function buffer holds two Transfer Frames.
let mut virtual_channel_packet_processing_buffer = [0u8; 64];
let mut virtual_channel_generation_buffer = [0u8; 128];
let mut all_frames_generation_buffer = [0u8; 64];
let mut transfer_frame_data_field_buffer = [0u8; 64];

let virtual_channel_packet_processing_function = match VirtualChannelPacketProcessingFunction::new(&physical_channel, &master_channel, &virtual_channel, false, &mut virtual_channel_packet_processing_buffer) {
    Ok(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
    Err(virtual_channel_packet_processing_function_error) => panic!("invalid virtual channel packet processing function: {:?}", virtual_channel_packet_processing_function_error),
};

let virtual_channel_generation_function = match VirtualChannelGenerationFunction::<Parameters, NoTimer, _>::new(physical_channel, master_channel, virtual_channel, None, NoSpaceDataLinkSecurity, &mut virtual_channel_generation_buffer) {
    Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
    Err(virtual_channel_generation_function_error) => panic!("invalid virtual channel generation function: {:?}", virtual_channel_generation_function_error),
};

let virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(physical_channel, master_channel) {
    Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
    Err(virtual_channel_multiplexing_function_error) => panic!("invalid virtual channel multiplexing function: {:?}", virtual_channel_multiplexing_function_error),
};

let all_frames_generation_function = match AllFramesGenerationFunction::new(physical_channel, &mut all_frames_generation_buffer) {
    Ok(all_frames_generation_function) => all_frames_generation_function,
    Err(all_frames_generation_function_error) => panic!("invalid all frames generation function: {:?}", all_frames_generation_function_error),
};

let mut virtual_channel_packet_processing_functions = [virtual_channel_packet_processing_function];
let mut virtual_channel_generation_functions = [virtual_channel_generation_function];
let virtual_channel_multiplexing_functions = [virtual_channel_multiplexing_function];

let mut sending_end = match SendingEnd::new(&mut [], &mut [], &mut [], &[], &mut virtual_channel_packet_processing_functions, &mut virtual_channel_generation_functions, &virtual_channel_multiplexing_functions, &mut [], None, all_frames_generation_function, &mut transfer_frame_data_field_buffer, &[], &[]) {
    Ok(sending_end) => sending_end,
    Err(sending_end_error) => panic!("invalid sending end: {:?}", sending_end_error),
};

// Receiving end.
let mut virtual_channel_packet_extraction_buffer = [0u8; 128];

let all_frames_reception_function = match AllFramesReceptionFunction::new(physical_channel, &master_channels, &virtual_channels) {
    Ok(all_frames_reception_function) => all_frames_reception_function,
    Err(all_frames_reception_function_error) => panic!("invalid all frames reception function: {:?}", all_frames_reception_function_error),
};

let master_channel_reception_function = match MasterChannelReceptionFunction::new(physical_channel, master_channel) {
    Ok(master_channel_reception_function) => master_channel_reception_function,
    Err(master_channel_reception_function_error) => panic!("invalid master channel reception function: {:?}", master_channel_reception_function_error),
};

let virtual_channel_demultiplexing_function = match VirtualChannelDemultiplexingFunction::new(physical_channel, master_channel, &mut []) {
    Ok(virtual_channel_demultiplexing_function) => virtual_channel_demultiplexing_function,
    Err(virtual_channel_demultiplexing_function_error) => panic!("invalid virtual channel demultiplexing function: {:?}", virtual_channel_demultiplexing_function_error),
};

let virtual_channel_reception_function = match VirtualChannelReceptionFunction::<Parameters, _>::new(physical_channel, master_channel, virtual_channel, None, NoSpaceDataLinkSecurity) {
    Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
    Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
};

let virtual_channel_packet_extraction_function = match VirtualChannelPacketExtractionFunction::new(&physical_channel, &master_channel, &virtual_channel, SpacePacketAndEncapsulationPacket, &mut virtual_channel_packet_extraction_buffer) {
    Ok(virtual_channel_packet_extraction_function) => virtual_channel_packet_extraction_function,
    Err(virtual_channel_packet_extraction_function_error) => panic!("invalid virtual channel packet extraction function: {:?}", virtual_channel_packet_extraction_function_error),
};

let mut master_channel_reception_functions = [master_channel_reception_function];
let mut virtual_channel_demultiplexing_functions = [virtual_channel_demultiplexing_function];
let mut virtual_channel_reception_functions = [virtual_channel_reception_function];
let mut virtual_channel_packet_extraction_functions = [virtual_channel_packet_extraction_function];

let mut receiving_end = match ReceivingEnd::new(all_frames_reception_function, None, &mut master_channel_reception_functions, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut virtual_channel_packet_extraction_functions, &mut [], &[], &mut [], &mut [], &[]) {
    Ok(receiving_end) => receiving_end,
    Err(receiving_end_error) => panic!("invalid receiving end: {:?}", receiving_end_error),
};

// VCP.request
let space_packet = [0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB];
let virtual_channel_packet_request = VirtualChannelPacketRequest::new(&space_packet, global_virtual_channel_identifier, 0, 7, ServiceType::Expedited);
let mut data = [0u8; 64];
let mut data_length = 0;

let mut sending_end_outputs = match sending_end.virtual_channel_packet_request(&virtual_channel_packet_request) {
    Ok(sending_end_outputs) => sending_end_outputs,
    Err(sending_end_error) => panic!("virtual channel packet request failed: {:?}", sending_end_error),
};

loop {
    match sending_end_outputs.poll() {
        Ok(Some(SendingEndOutput::ChannelCodingRequest(channel_coding_request))) => {
            // Pass the data unit to the channel coding sublayer, then report its response.
            data_length = channel_coding_request.data_unit.len();
            data[..data_length].copy_from_slice(channel_coding_request.data_unit);
        },
        Ok(Some(SendingEndOutput::CommunicationsOperationProcedureNotification(_))) => continue,
        Ok(None) => break,
        Err(sending_end_error) => panic!("virtual channel packet request failed: {:?}", sending_end_error),
    }

    if let Err(sending_end_error) = sending_end_outputs.response(true) {
        panic!("response failed: {:?}", sending_end_error);
    }
}

// VCP.indication
let mut packets = 0;
let mut receiving_end_indications = receiving_end.receive(&mut data[..data_length]);

loop {
    match receiving_end_indications.poll() {
        Ok(Some(Indication::VirtualChannelPacketIndication(virtual_channel_packet_indication))) => {
            assert_eq!(virtual_channel_packet_indication.packet, &space_packet);
            assert_eq!(virtual_channel_packet_indication.global_virtual_channel_identifier, global_virtual_channel_identifier);

            packets += 1;
        },
        Ok(Some(_)) => (),
        Ok(None) => break,
        Err(receiving_end_error) => panic!("data reception failed: {:?}", receiving_end_error),
    }
}

assert_eq!(packets, 1);
```
