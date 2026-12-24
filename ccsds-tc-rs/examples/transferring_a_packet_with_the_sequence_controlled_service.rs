//! Transfers a Space Packet with the Sequence-Controlled Service through the sync sending end and receiving end, initiating the AD Service of FOP-1 with a Directive.request first.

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
use ccsds_tc_rs::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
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

const MAXIMUM_TRANSFER_FRAME_LENGTH: usize = 64;
const SPACECRAFT_IDENTIFIER: u16 = 0x2A;
const VIRTUAL_CHANNEL_IDENTIFIER: u8 = 2;
const SPACE_PACKET: [u8; 8] = [0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB];

// Managed parameters: Virtual Channel 2 of spacecraft 0x2A carries Space Packets without a Segment Header.
const PHYSICAL_CHANNEL: PhysicalChannelManagedParameters = PhysicalChannelManagedParameters {
    maximum_transfer_frame_length: MAXIMUM_TRANSFER_FRAME_LENGTH,
    transfer_frame_version_number: 0,
    valid_spacecraft_identifiers: &[SPACECRAFT_IDENTIFIER],
    presence_of_frame_error_control: true,
    maximum_number_of_transfer_frames_given_to_the_coding_sublayer_as_a_single_data_unit: 1,
    maximum_length_of_data_unit_given_to_the_coding_sublayer: MAXIMUM_TRANSFER_FRAME_LENGTH,
    maximum_value_for_the_repetitions_parameter_to_the_coding_sublayer: 1,
};

const MASTER_CHANNEL: MasterChannelManagedParameters = MasterChannelManagedParameters {
    maximum_transfer_frame_length: MAXIMUM_TRANSFER_FRAME_LENGTH,
    spacecraft_identifier: SPACECRAFT_IDENTIFIER,
    valid_virtual_channel_identifiers: &[VIRTUAL_CHANNEL_IDENTIFIER],
};

const VIRTUAL_CHANNEL: VirtualChannelManagedParameters = VirtualChannelManagedParameters {
    maximum_transfer_frame_length: MAXIMUM_TRANSFER_FRAME_LENGTH,
    spacecraft_identifier: SPACECRAFT_IDENTIFIER,
    virtual_channel_identifier: VIRTUAL_CHANNEL_IDENTIFIER,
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

const FRAME_OPERATION_PROCEDURE: FrameOperationProcedureManagedParameters = FrameOperationProcedureManagedParameters {
    timer_initial_value: 100,
    transmission_limit: 3,
    fop_sliding_window_width: 2,
    timeout_type: TimeoutType::Alert,
};

const FRAME_ACCEPTANCE_AND_REPORTING_MECHANISM: FrameAcceptanceAndReportingMechanismManagedParameters = FrameAcceptanceAndReportingMechanismManagedParameters {
    type_ad_frame_retransmission: TypeAdFrameRetransmission::Allowed,
    farm_sliding_window_width: 20,
    farm_positive_window_width: 10,
    farm_negative_window_width: 10,
    communications_link_control_word_reporting_period: 1_000_000,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Parameters;

impl TcSpaceDataLinkProtocolParameters for Parameters {
    type ServiceDataUnitIdentifier = u32;
    type DirectiveIdentifier = u32;
}

// The caller calls `SendingEnd::timer_expired` when the timer expires.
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

fn print_notification(communications_operation_procedure_notification: &CommunicationsOperationProcedureNotification<Parameters>) {
    match communications_operation_procedure_notification {
        CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(directive_notify_indication) => {
            println!("transferring_a_packet_with_the_sequence_controlled_service: Directive-Notify.indication {}, {:?}", directive_notify_indication.directive_identifier, directive_notify_indication.notification_type);
        },
        CommunicationsOperationProcedureNotification::AsyncNotifyIndication(async_notify_indication) => {
            println!("transferring_a_packet_with_the_sequence_controlled_service: Async-Notify.indication {:?}", async_notify_indication.notification_type);
        },
        CommunicationsOperationProcedureNotification::FrameDataUnitNotifyIndication(frame_data_unit_notify_indication) => {
            println!("transferring_a_packet_with_the_sequence_controlled_service: VCP-Notify.indication {:?}, {:?}", frame_data_unit_notify_indication.service_data_unit_identifier, frame_data_unit_notify_indication.notification_type);
        },
    }
}

fn run() -> Result<(), &'static str> {
    let master_channel_identifier = match MasterChannelIdentifier::new(0, SPACECRAFT_IDENTIFIER) {
        Ok(master_channel_identifier) => master_channel_identifier,
        Err(_) => return Err("invalid master channel identifier"),
    };

    let global_virtual_channel_identifier = match GlobalVirtualChannelIdentifier::new(master_channel_identifier, VIRTUAL_CHANNEL_IDENTIFIER) {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(_) => return Err("invalid global virtual channel identifier"),
    };

    // Sending end. FOP-1 holds the Frame Data Units that wait for transmission or acknowledgement. The Virtual Channel Generation Function buffer holds two Transfer Frames.
    let mut wait_queue_buffer = [0u8; MAXIMUM_TRANSFER_FRAME_LENGTH];
    let mut sent_queue_buffers = [[0u8; MAXIMUM_TRANSFER_FRAME_LENGTH]; 2];
    let mut sent_queue_entries = sent_queue_buffers.each_mut().map(|buffer| SentQueueEntry::new(buffer));
    let mut virtual_channel_generation_buffer = [0u8; 2 * MAXIMUM_TRANSFER_FRAME_LENGTH];

    let frame_operation_procedure = match FrameOperationProcedure::new(global_virtual_channel_identifier, FRAME_OPERATION_PROCEDURE, TransmissionTimer { remaining: None }, WaitQueue::new(&mut wait_queue_buffer), SentQueue::new(&mut sent_queue_entries)) {
        Ok(frame_operation_procedure) => frame_operation_procedure,
        Err(_) => return Err("invalid FOP-1"),
    };

    let virtual_channel_packet_processing_function = match VirtualChannelPacketProcessingFunction::new(VIRTUAL_CHANNEL) {
        Ok(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
        Err(_) => return Err("invalid virtual channel packet processing function"),
    };

    let virtual_channel_generation_function = match VirtualChannelGenerationFunction::<Parameters, _, _>::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, VIRTUAL_CHANNEL, &[], frame_operation_procedure, NoSpaceDataLinkSecurity, &mut virtual_channel_generation_buffer) {
        Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
        Err(_) => return Err("invalid virtual channel generation function"),
    };

    let virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(&PHYSICAL_CHANNEL, MASTER_CHANNEL) {
        Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
        Err(_) => return Err("invalid virtual channel multiplexing function"),
    };

    let all_frames_generation_function = match AllFramesGenerationFunction::new(PHYSICAL_CHANNEL) {
        Ok(all_frames_generation_function) => all_frames_generation_function,
        Err(_) => return Err("invalid all frames generation function"),
    };

    let virtual_channel_packet_processing_functions = [virtual_channel_packet_processing_function];
    let mut virtual_channel_generation_functions = [virtual_channel_generation_function];
    let virtual_channel_multiplexing_functions = [virtual_channel_multiplexing_function];
    let mut sending_end = SendingEnd::new(&[], &[], &[], &virtual_channel_packet_processing_functions, &mut virtual_channel_generation_functions, &virtual_channel_multiplexing_functions, None, all_frames_generation_function);

    // Receiving end.
    let frame_acceptance_and_reporting_mechanism = match FrameAcceptanceAndReportingMechanism::<TcCommunicationsOperationProcedureParameters<Parameters>>::new(global_virtual_channel_identifier, FRAME_ACCEPTANCE_AND_REPORTING_MECHANISM) {
        Ok(frame_acceptance_and_reporting_mechanism) => frame_acceptance_and_reporting_mechanism,
        Err(_) => return Err("invalid FARM-1"),
    };

    let all_frames_reception_function = match AllFramesReceptionFunction::new(PHYSICAL_CHANNEL) {
        Ok(all_frames_reception_function) => all_frames_reception_function,
        Err(_) => return Err("invalid all frames reception function"),
    };

    let virtual_channel_reception_function = match VirtualChannelReceptionFunction::new(PHYSICAL_CHANNEL, VIRTUAL_CHANNEL, &[], frame_acceptance_and_reporting_mechanism, NoSpaceDataLinkSecurity) {
        Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
        Err(_) => return Err("invalid virtual channel reception function"),
    };

    let virtual_channel_packet_extraction_function = match VirtualChannelPacketExtractionFunction::new(VIRTUAL_CHANNEL, SpacePacketLengthField) {
        Ok(virtual_channel_packet_extraction_function) => virtual_channel_packet_extraction_function,
        Err(_) => return Err("invalid virtual channel packet extraction function"),
    };

    let virtual_channel_demultiplexing_functions = [VirtualChannelDemultiplexingFunction::new(MASTER_CHANNEL, &[])];
    let mut virtual_channel_reception_functions = [virtual_channel_reception_function];
    let virtual_channel_packet_extraction_functions = [virtual_channel_packet_extraction_function];
    let mut receiving_end = ReceivingEnd::new(all_frames_reception_function, MasterChannelDemultiplexingFunction::new(&[]), &virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &[], &mut [], &mut [], &virtual_channel_packet_extraction_functions);

    // Directive.request: initiate the AD Service of FOP-1.
    let directive_request = DirectiveRequest::new(global_virtual_channel_identifier, 1, DirectiveType::InitiateAdServiceWithoutCommunicationsLinkControlWordCheck);

    let mut sending_end_outputs = match sending_end.directive_request(directive_request) {
        Ok(sending_end_outputs) => sending_end_outputs,
        Err(_) => return Err("directive request failed"),
    };

    loop {
        match sending_end_outputs.poll() {
            Ok(Some(SendingEndOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => print_notification(&communications_operation_procedure_notification),
            Ok(Some(SendingEndOutput::ChannelCodingRequest(_))) => return Err("unexpected channel coding request"),
            Ok(None) => break,
            Err(_) => return Err("directive request failed"),
        }
    }

    // VCP.request
    let virtual_channel_packet_request = VirtualChannelPacketRequest::<_, Parameters>::new(&SPACE_PACKET, global_virtual_channel_identifier, 0, 7, ServiceType::SequenceControlled);
    let mut data = [0u8; MAXIMUM_TRANSFER_FRAME_LENGTH];
    let mut data_length = None;

    let mut sending_end_outputs = match sending_end.virtual_channel_packet_request(&virtual_channel_packet_request) {
        Ok(sending_end_outputs) => sending_end_outputs,
        Err(_) => return Err("virtual channel packet request failed"),
    };

    loop {
        match sending_end_outputs.poll() {
            Ok(Some(SendingEndOutput::ChannelCodingRequest(channel_coding_request))) => {
                println!("transferring_a_packet_with_the_sequence_controlled_service: ChannelCoding.request {:02X?}", channel_coding_request.data_unit);

                // Pass the data unit to the channel coding sublayer, then report its response.
                let data_unit_length = channel_coding_request.data_unit.len();

                match data.get_mut(..data_unit_length) {
                    Some(destination) => destination.copy_from_slice(channel_coding_request.data_unit),
                    None => return Err("data unit too long"),
                }

                data_length = Some(data_unit_length);
            },
            Ok(Some(SendingEndOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => {
                print_notification(&communications_operation_procedure_notification);

                continue;
            },
            Ok(None) => break,
            Err(_) => return Err("virtual channel packet request failed"),
        }

        if sending_end_outputs.response(true).is_err() {
            return Err("response failed");
        }
    }

    let data = match data_length {
        Some(data_length) => match data.get_mut(..data_length) {
            Some(data) => data,
            None => return Err("data unit too long"),
        },
        None => return Err("missing channel coding request"),
    };

    // VCP.indication
    let mut packets = 0;
    let mut receiving_end_indications = receiving_end.receive(data);

    loop {
        match receiving_end_indications.poll() {
            Ok(Some(Indication::VirtualChannelPacketIndication(virtual_channel_packet_indication))) => {
                println!("transferring_a_packet_with_the_sequence_controlled_service: VCP.indication {:02X?}, {:?}", virtual_channel_packet_indication.packet, virtual_channel_packet_indication.service_type);

                if virtual_channel_packet_indication.packet != SPACE_PACKET {
                    return Err("unexpected packet");
                }

                if virtual_channel_packet_indication.global_virtual_channel_identifier != global_virtual_channel_identifier {
                    return Err("unexpected global virtual channel identifier");
                }

                packets += 1;
            },
            Ok(Some(_)) => return Err("unexpected indication"),
            Ok(None) => break,
            Err(_) => return Err("data reception failed"),
        }
    }

    if packets != 1 {
        return Err("unexpected number of packets");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("transferring_a_packet_with_the_sequence_controlled_service: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("transferring_a_packet_with_the_sequence_controlled_service: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
