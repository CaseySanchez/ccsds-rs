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

- The Channel Coding Sublayer at the sending end implements `Deliver<ChannelCodingRequest<'a>>`; at the receiving end it implements `Receive` with `Item<'b> = &'b mut [u8]`. The COP Management user implements `Deliver<CommunicationsOperationProcedureNotification<Parameters>>`, and the service users implement `Deliver<Indication<'a>>`.
- A Transfer Frame that the Channel Coding Sublayer rejects is reported to FOP-1 through `response(false)`, and the resulting notifications are delivered to the COP Management user; the lower-layer error is not returned. A rejected VCF or MCF request, which has no COP, returns `LowerError`.
- FOP-1 timers stay caller-implemented through `ccsds_cop1_rs::function::Timer`. The caller reports an expiration as `SendingEndInput::TimerExpired`, and the CLCW from the return link as `CommunicationsLinkControlWordArrived`.
- `run` receives each `SendingEndInput` with `Item<'b> = SendingEndInput<'b, &'b [u8], Parameters>`, applies it, delivers every output, and repeats until an error. The receiving end has one input and no `run`.
- Spawning `run` as a task requires `'static` pools (e.g., `static_cell::StaticCell` or `Box::leak`).

## Examples

The service providers are sans-I/O. Each method takes a primitive, or data received from the channel coding sublayer, and returns the outputs for the caller to deliver. A provider is assembled from one instance of each protocol function per channel, and the caller supplies every pool and buffer.

### Transferring a Packet with the Sequence-Controlled Service

Both ends share the managed parameters. A Directive.request initiates the AD Service of FOP-1 before the first sequence-controlled Packet. Each Transfer Frame returned by the sending end is answered with the accept or reject response of the channel coding sublayer.

```rust
use ccsds_cop1_rs::function::Timer;
use ccsds_cop1_rs::function::frame_acceptance_and_reporting_mechanism::frame_acceptance_and_reporting_mechanism::FrameAcceptanceAndReportingMechanism;
use ccsds_cop1_rs::function::frame_operation_procedure::frame_operation_procedure::FrameOperationProcedure;
use ccsds_cop1_rs::function::frame_operation_procedure::sent_queue::SentQueue;
use ccsds_cop1_rs::function::frame_operation_procedure::sent_queue::SentQueueEntry;
use ccsds_cop1_rs::function::frame_operation_procedure::wait_queue::WaitQueue;
use ccsds_cop1_rs::function::managed_parameters::FrameAcceptanceAndReportingMechanismManagedParameters;
use ccsds_cop1_rs::function::managed_parameters::FrameOperationProcedureManagedParameters;
use ccsds_cop1_rs::function::managed_parameters::TimeoutType;
use ccsds_cop1_rs::function::managed_parameters::TypeAdFrameRetransmission;
use ccsds_cop1_rs::service::directive_request::DirectiveType;
use ccsds_tc_rs::function::NoSpaceDataLinkSecurity;
use ccsds_tc_rs::function::PacketLengthField;
use ccsds_tc_rs::function::all_frames_generation_function::all_frames_generation_function::AllFramesGenerationFunction;
use ccsds_tc_rs::function::all_frames_reception_function::all_frames_reception_function::AllFramesReceptionFunction;
use ccsds_tc_rs::function::managed_parameters::Blocking;
use ccsds_tc_rs::function::managed_parameters::MasterChannelManagedParameters;
use ccsds_tc_rs::function::managed_parameters::PacketTransferManagedParameters;
use ccsds_tc_rs::function::managed_parameters::PhysicalChannelManagedParameters;
use ccsds_tc_rs::function::managed_parameters::PresenceOfSegmentHeader;
use ccsds_tc_rs::function::managed_parameters::VirtualChannelDataFieldContent;
use ccsds_tc_rs::function::managed_parameters::VirtualChannelManagedParameters;
use ccsds_tc_rs::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
use ccsds_tc_rs::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
use ccsds_tc_rs::function::virtual_channel_generation_function::virtual_channel_generation_function::VirtualChannelGenerationFunction;
use ccsds_tc_rs::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
use ccsds_tc_rs::function::virtual_channel_packet_extraction_function::virtual_channel_packet_extraction_function::VirtualChannelPacketExtractionFunction;
use ccsds_tc_rs::function::virtual_channel_packet_processing_function::virtual_channel_packet_processing_function::VirtualChannelPacketProcessingFunction;
use ccsds_tc_rs::function::virtual_channel_reception_function::virtual_channel_reception_function::VirtualChannelReceptionFunction;
use ccsds_tc_rs::service::GlobalVirtualChannelIdentifier;
use ccsds_tc_rs::service::MasterChannelIdentifier;
use ccsds_tc_rs::service::ServiceType;
use ccsds_tc_rs::service::TcSpaceDataLinkProtocolParameters;
use ccsds_tc_rs::service::communications_operation_procedure_management_service::TcCommunicationsOperationProcedureParameters;
use ccsds_tc_rs::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
use ccsds_tc_rs::service::receiving_end::Indication;
use ccsds_tc_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_tc_rs::service::sending_end::SendingEndOutput;
use ccsds_tc_rs::service::sending_end::sending_end::SendingEnd;
use ccsds_tc_rs::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Parameters;

impl TcSpaceDataLinkProtocolParameters for Parameters {
    type ServiceDataUnitIdentifier = u32;
    type DirectiveIdentifier = u32;
}

// Call `SendingEnd::timer_expired` when the timer expires.
struct TransmissionTimer {
    remaining: Option<u32>,
}

impl Timer for TransmissionTimer {
    fn start(&mut self, timer_initial_value: u32) {
        self.remaining = Some(timer_initial_value);
    }

    fn cancel(&mut self) {
        self.remaining = None;
    }
}

// The caller supplies the Packet Version Number and length of each Packet format that it uses.
struct SpacePacketLengthField;

impl PacketLengthField for SpacePacketLengthField {
    fn packet_version_number(&self, packet: &[u8]) -> Option<u8> {
        packet.first().map(|octet| octet >> 5)
    }

    fn packet_length(&self, _packet_version_number: u8, packet: &[u8]) -> Option<usize> {
        match (packet.get(4), packet.get(5)) {
            (Some(high), Some(low)) => Some(usize::from(u16::from_be_bytes([*high, *low])) + 7),
            _ => None,
        }
    }
}

// Managed parameters: Virtual Channel 2 of spacecraft 0x2A carries Space Packets without a Segment Header.
let physical_channel = PhysicalChannelManagedParameters {
    maximum_transfer_frame_length: 64,
    transfer_frame_version_number: 0,
    valid_spacecraft_identifiers: &[0x2A],
    presence_of_frame_error_control: true,
    maximum_number_of_transfer_frames_given_to_the_coding_sublayer_as_a_single_data_unit: 1,
    maximum_length_of_data_unit_given_to_the_coding_sublayer: 64,
    maximum_value_for_the_repetitions_parameter_to_the_coding_sublayer: 1,
};

let master_channel = MasterChannelManagedParameters {
    maximum_transfer_frame_length: 64,
    spacecraft_identifier: 0x2A,
    valid_virtual_channel_identifiers: &[2],
};

let virtual_channel = VirtualChannelManagedParameters {
    maximum_transfer_frame_length: 64,
    spacecraft_identifier: 0x2A,
    virtual_channel_identifier: 2,
    presence_of_segment_header: PresenceOfSegmentHeader::Absent {
        data_field_content: VirtualChannelDataFieldContent::Packets {
            blocking: Blocking::Permitted,
            packet_transfer: PacketTransferManagedParameters {
                valid_packet_version_numbers: &[0],
                maximum_packet_length: 48,
                incomplete_packets_required: false,
            },
        },
        space_data_link_security: None,
    },
    repetitions_for_type_a_service: 1,
    repetitions_for_control_commands: 1,
};

let master_channel_identifier = match MasterChannelIdentifier::new(0, 0x2A) {
    Ok(master_channel_identifier) => master_channel_identifier,
    Err(service_error) => panic!("invalid master channel identifier: {:?}", service_error),
};

let global_virtual_channel_identifier = match GlobalVirtualChannelIdentifier::new(master_channel_identifier, 2) {
    Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
    Err(service_error) => panic!("invalid global virtual channel identifier: {:?}", service_error),
};

// Sending end. FOP-1 holds the Frame Data Units that wait for transmission or acknowledgement. The Virtual Channel Generation Function buffer holds two Transfer Frames.
let frame_operation_procedure_managed_parameters = FrameOperationProcedureManagedParameters {
    timer_initial_value: 100,
    transmission_limit: 3,
    fop_sliding_window_width: 2,
    timeout_type: TimeoutType::Alert,
};

let mut wait_queue_buffer = [0u8; 64];
let mut sent_queue_buffers = [[0u8; 64]; 2];
let mut sent_queue_entries = sent_queue_buffers.each_mut().map(|buffer| SentQueueEntry::new(buffer));
let mut virtual_channel_generation_buffer = [0u8; 128];

let frame_operation_procedure = match FrameOperationProcedure::new(global_virtual_channel_identifier, frame_operation_procedure_managed_parameters, TransmissionTimer { remaining: None }, WaitQueue::new(&mut wait_queue_buffer), SentQueue::new(&mut sent_queue_entries)) {
    Ok(frame_operation_procedure) => frame_operation_procedure,
    Err(frame_operation_procedure_error) => panic!("invalid FOP-1: {:?}", frame_operation_procedure_error),
};

let virtual_channel_packet_processing_function = match VirtualChannelPacketProcessingFunction::new(virtual_channel) {
    Ok(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
    Err(virtual_channel_packet_processing_function_error) => panic!("invalid virtual channel packet processing function: {:?}", virtual_channel_packet_processing_function_error),
};

let virtual_channel_generation_function = match VirtualChannelGenerationFunction::<Parameters, _, _>::new(physical_channel, master_channel, virtual_channel, &[], frame_operation_procedure, NoSpaceDataLinkSecurity, &mut virtual_channel_generation_buffer) {
    Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
    Err(virtual_channel_generation_function_error) => panic!("invalid virtual channel generation function: {:?}", virtual_channel_generation_function_error),
};

let virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(&physical_channel, master_channel) {
    Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
    Err(virtual_channel_multiplexing_function_error) => panic!("invalid virtual channel multiplexing function: {:?}", virtual_channel_multiplexing_function_error),
};

let all_frames_generation_function = match AllFramesGenerationFunction::new(physical_channel) {
    Ok(all_frames_generation_function) => all_frames_generation_function,
    Err(all_frames_generation_function_error) => panic!("invalid all frames generation function: {:?}", all_frames_generation_function_error),
};

let virtual_channel_packet_processing_functions = [virtual_channel_packet_processing_function];
let mut virtual_channel_generation_functions = [virtual_channel_generation_function];
let virtual_channel_multiplexing_functions = [virtual_channel_multiplexing_function];
let mut sending_end = SendingEnd::new(&[], &[], &[], &virtual_channel_packet_processing_functions, &mut virtual_channel_generation_functions, &virtual_channel_multiplexing_functions, None, all_frames_generation_function);

// Receiving end.
let frame_acceptance_and_reporting_mechanism_managed_parameters = FrameAcceptanceAndReportingMechanismManagedParameters {
    type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed,
    farm_sliding_window_width: 20,
    farm_positive_window_width: 10,
    farm_negative_window_width: 10,
    communications_link_control_word_reporting_period: 1_000_000,
};

let frame_acceptance_and_reporting_mechanism = match FrameAcceptanceAndReportingMechanism::<TcCommunicationsOperationProcedureParameters<Parameters>>::new(global_virtual_channel_identifier, frame_acceptance_and_reporting_mechanism_managed_parameters) {
    Ok(frame_acceptance_and_reporting_mechanism) => frame_acceptance_and_reporting_mechanism,
    Err(frame_acceptance_and_reporting_mechanism_error) => panic!("invalid FARM-1: {:?}", frame_acceptance_and_reporting_mechanism_error),
};

let all_frames_reception_function = match AllFramesReceptionFunction::new(physical_channel) {
    Ok(all_frames_reception_function) => all_frames_reception_function,
    Err(all_frames_reception_function_error) => panic!("invalid all frames reception function: {:?}", all_frames_reception_function_error),
};

let virtual_channel_reception_function = match VirtualChannelReceptionFunction::new(physical_channel, virtual_channel, &[], frame_acceptance_and_reporting_mechanism, NoSpaceDataLinkSecurity) {
    Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
    Err(virtual_channel_reception_function_error) => panic!("invalid virtual channel reception function: {:?}", virtual_channel_reception_function_error),
};

let virtual_channel_packet_extraction_function = match VirtualChannelPacketExtractionFunction::new(virtual_channel, SpacePacketLengthField) {
    Ok(virtual_channel_packet_extraction_function) => virtual_channel_packet_extraction_function,
    Err(virtual_channel_packet_extraction_function_error) => panic!("invalid virtual channel packet extraction function: {:?}", virtual_channel_packet_extraction_function_error),
};

let virtual_channel_demultiplexing_functions = [VirtualChannelDemultiplexingFunction::new(master_channel, &[])];
let mut virtual_channel_reception_functions = [virtual_channel_reception_function];
let virtual_channel_packet_extraction_functions = [virtual_channel_packet_extraction_function];
let mut receiving_end = ReceivingEnd::new(all_frames_reception_function, MasterChannelDemultiplexingFunction::new(&[]), &virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &[], &mut [], &mut [], &virtual_channel_packet_extraction_functions);

// Directive.request
let directive_request = DirectiveRequest::new(global_virtual_channel_identifier, 1, DirectiveType::InitiateAdServiceWithoutCommunicationsLinkControlWordCheck);

let mut sending_end_outputs = match sending_end.directive_request(directive_request) {
    Ok(sending_end_outputs) => sending_end_outputs,
    Err(sending_end_error) => panic!("directive request failed: {:?}", sending_end_error),
};

loop {
    match sending_end_outputs.poll() {
        Ok(Some(_)) => (),
        Ok(None) => break,
        Err(sending_end_error) => panic!("directive request failed: {:?}", sending_end_error),
    }
}

drop(sending_end_outputs);

// VCP.request
let space_packet = [0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB];
let virtual_channel_packet_request = VirtualChannelPacketRequest::new(&space_packet, global_virtual_channel_identifier, 0, 7, ServiceType::SequenceControlled);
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
