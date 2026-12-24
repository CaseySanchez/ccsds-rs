//! Transfers a Space Packet over a Virtual Channel with no COP in effect, from a VCP.request at the sync sending end to a VCP.indication at the sync receiving end.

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

const TRANSFER_FRAME_VERSION_NUMBER: u8 = 0b1100;
const SPACECRAFT_IDENTIFIER: u16 = 0x1234;
const VIRTUAL_CHANNEL_IDENTIFIER: u8 = 2;
const TRANSFER_FRAME_LENGTH: usize = 64;
const SPACE_PACKET: [u8; 8] = [0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB];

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

fn run() -> Result<(), &'static str> {
    // Managed parameters: variable-length Transfer Frames of up to 64 octets on spacecraft 0x1234, whose Virtual Channel 2 carries Space Packets.
    let physical_channel = PhysicalChannelManagedParameters {
        physical_channel_name: "example",
        physical_channel_transfer_frame_type: TransferFrameType::VariableLength,
        transfer_frame_length: TRANSFER_FRAME_LENGTH,
        transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER,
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
        spacecraft_identifier: SPACECRAFT_IDENTIFIER,
        source_or_destination_identifier: SourceOrDestinationIdentifier::Source,
        valid_virtual_channel_identifiers: &[VIRTUAL_CHANNEL_IDENTIFIER],
        inclusion_of_operational_control_field_required: false,
    };

    let virtual_channel = VirtualChannelManagedParameters {
        virtual_channel_transfer_frame_type: TransferFrameType::VariableLength,
        spacecraft_identifier: SPACECRAFT_IDENTIFIER,
        virtual_channel_identifier: VIRTUAL_CHANNEL_IDENTIFIER,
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

    let master_channel_identifier = match MasterChannelIdentifier::new(TRANSFER_FRAME_VERSION_NUMBER, SPACECRAFT_IDENTIFIER) {
        Ok(master_channel_identifier) => master_channel_identifier,
        Err(_) => return Err("invalid master channel identifier"),
    };

    let global_virtual_channel_identifier = match GlobalVirtualChannelIdentifier::new(master_channel_identifier, VIRTUAL_CHANNEL_IDENTIFIER) {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(_) => return Err("invalid global virtual channel identifier"),
    };

    // Sending end. The Virtual Channel Generation Function buffer holds two Transfer Frames.
    let mut virtual_channel_packet_processing_buffer = [0u8; TRANSFER_FRAME_LENGTH];
    let mut virtual_channel_generation_buffer = [0u8; 2 * TRANSFER_FRAME_LENGTH];
    let mut all_frames_generation_buffer = [0u8; TRANSFER_FRAME_LENGTH];
    let mut transfer_frame_data_field_buffer = [0u8; TRANSFER_FRAME_LENGTH];

    let virtual_channel_packet_processing_function = match VirtualChannelPacketProcessingFunction::new(&physical_channel, &master_channel, &virtual_channel, false, &mut virtual_channel_packet_processing_buffer) {
        Ok(virtual_channel_packet_processing_function) => virtual_channel_packet_processing_function,
        Err(_) => return Err("invalid virtual channel packet processing function"),
    };

    let virtual_channel_generation_function = match VirtualChannelGenerationFunction::<Parameters, NoTimer, _>::new(physical_channel, master_channel, virtual_channel, None, NoSpaceDataLinkSecurity, &mut virtual_channel_generation_buffer) {
        Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
        Err(_) => return Err("invalid virtual channel generation function"),
    };

    let virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(physical_channel, master_channel) {
        Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
        Err(_) => return Err("invalid virtual channel multiplexing function"),
    };

    let all_frames_generation_function = match AllFramesGenerationFunction::new(physical_channel, &mut all_frames_generation_buffer) {
        Ok(all_frames_generation_function) => all_frames_generation_function,
        Err(_) => return Err("invalid all frames generation function"),
    };

    let mut virtual_channel_packet_processing_functions = [virtual_channel_packet_processing_function];
    let mut virtual_channel_generation_functions = [virtual_channel_generation_function];
    let virtual_channel_multiplexing_functions = [virtual_channel_multiplexing_function];

    let mut sending_end = match SendingEnd::new(&mut [], &mut [], &mut [], &[], &mut virtual_channel_packet_processing_functions, &mut virtual_channel_generation_functions, &virtual_channel_multiplexing_functions, &mut [], None, all_frames_generation_function, &mut transfer_frame_data_field_buffer, &[], &[]) {
        Ok(sending_end) => sending_end,
        Err(_) => return Err("invalid sending end"),
    };

    // Receiving end.
    let mut virtual_channel_packet_extraction_buffer = [0u8; 2 * TRANSFER_FRAME_LENGTH];

    let all_frames_reception_function = match AllFramesReceptionFunction::new(physical_channel, &master_channels, &virtual_channels) {
        Ok(all_frames_reception_function) => all_frames_reception_function,
        Err(_) => return Err("invalid all frames reception function"),
    };

    let master_channel_reception_function = match MasterChannelReceptionFunction::new(physical_channel, master_channel) {
        Ok(master_channel_reception_function) => master_channel_reception_function,
        Err(_) => return Err("invalid master channel reception function"),
    };

    let virtual_channel_demultiplexing_function = match VirtualChannelDemultiplexingFunction::new(physical_channel, master_channel, &mut []) {
        Ok(virtual_channel_demultiplexing_function) => virtual_channel_demultiplexing_function,
        Err(_) => return Err("invalid virtual channel demultiplexing function"),
    };

    let virtual_channel_reception_function = match VirtualChannelReceptionFunction::<Parameters, _>::new(physical_channel, master_channel, virtual_channel, None, NoSpaceDataLinkSecurity) {
        Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
        Err(_) => return Err("invalid virtual channel reception function"),
    };

    let virtual_channel_packet_extraction_function = match VirtualChannelPacketExtractionFunction::new(&physical_channel, &master_channel, &virtual_channel, SpacePacketAndEncapsulationPacket, &mut virtual_channel_packet_extraction_buffer) {
        Ok(virtual_channel_packet_extraction_function) => virtual_channel_packet_extraction_function,
        Err(_) => return Err("invalid virtual channel packet extraction function"),
    };

    let mut master_channel_reception_functions = [master_channel_reception_function];
    let mut virtual_channel_demultiplexing_functions = [virtual_channel_demultiplexing_function];
    let mut virtual_channel_reception_functions = [virtual_channel_reception_function];
    let mut virtual_channel_packet_extraction_functions = [virtual_channel_packet_extraction_function];

    let mut receiving_end = match ReceivingEnd::new(all_frames_reception_function, None, &mut master_channel_reception_functions, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut virtual_channel_packet_extraction_functions, &mut [], &[], &mut [], &mut [], &[]) {
        Ok(receiving_end) => receiving_end,
        Err(_) => return Err("invalid receiving end"),
    };

    // VCP.request
    let virtual_channel_packet_request = VirtualChannelPacketRequest::new(&SPACE_PACKET, global_virtual_channel_identifier, 0, 7, ServiceType::Expedited);
    let mut data = [0u8; TRANSFER_FRAME_LENGTH];
    let mut data_length = 0;

    let mut sending_end_outputs = match sending_end.virtual_channel_packet_request(&virtual_channel_packet_request) {
        Ok(sending_end_outputs) => sending_end_outputs,
        Err(_) => return Err("virtual channel packet request failed"),
    };

    loop {
        match sending_end_outputs.poll() {
            Ok(Some(SendingEndOutput::ChannelCodingRequest(channel_coding_request))) => {
                println!("transferring_a_packet_over_a_virtual_channel: ChannelCoding.request {:02X?}", channel_coding_request.data_unit);

                // Pass the data unit to the Channel Coding Sublayer, then report its response.
                data_length = channel_coding_request.data_unit.len();

                match data.get_mut(..data_length) {
                    Some(destination) => destination.copy_from_slice(channel_coding_request.data_unit),
                    None => return Err("transfer frame too long"),
                }
            },
            Ok(Some(SendingEndOutput::CommunicationsOperationProcedureNotification(_))) => continue,
            Ok(None) => break,
            Err(_) => return Err("virtual channel packet request failed"),
        }

        if sending_end_outputs.response(true).is_err() {
            return Err("response failed");
        }
    }

    // VCP.indication
    let mut packets = 0;

    let received = match data.get_mut(..data_length) {
        Some(received) => received,
        None => return Err("transfer frame too long"),
    };

    let mut receiving_end_indications = receiving_end.receive(received);

    loop {
        match receiving_end_indications.poll() {
            Ok(Some(Indication::VirtualChannelPacketIndication(virtual_channel_packet_indication))) => {
                println!("transferring_a_packet_over_a_virtual_channel: VCP.indication {:02X?}, {:?}", virtual_channel_packet_indication.packet, virtual_channel_packet_indication.global_virtual_channel_identifier);

                if virtual_channel_packet_indication.packet != SPACE_PACKET {
                    return Err("unexpected packet");
                }

                if virtual_channel_packet_indication.global_virtual_channel_identifier != global_virtual_channel_identifier {
                    return Err("unexpected global virtual channel identifier");
                }

                packets += 1;
            },
            Ok(Some(_)) => (),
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
            println!("transferring_a_packet_over_a_virtual_channel: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("transferring_a_packet_over_a_virtual_channel: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
