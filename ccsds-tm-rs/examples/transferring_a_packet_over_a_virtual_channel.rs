//! Transfers a Space Packet over a Virtual Channel through the sync sending end into a released TM Transfer Frame, and extracts it with the sync receiving end into a VCP.indication.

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

const TRANSFER_FRAME_LENGTH: usize = 32;
// The Transfer Frame Data Field is the Transfer Frame less the 6-octet Transfer Frame Primary Header and the 2-octet Frame Error Control Field.
const TRANSFER_FRAME_DATA_FIELD_LENGTH: usize = TRANSFER_FRAME_LENGTH - 6 - 2;
const MAXIMUM_PACKET_LENGTH: usize = 64;
const TRANSFER_FRAME_VERSION_NUMBER: u8 = 0;
const SPACECRAFT_IDENTIFIER: u16 = 1;
const VIRTUAL_CHANNEL_IDENTIFIER: u8 = 0;
const PACKET_VERSION_NUMBER: u8 = 0;
const SPACE_PACKET: [u8; 8] = [0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB];

const PHYSICAL_CHANNEL: PhysicalChannelManagedParameters<'static> = PhysicalChannelManagedParameters {
    physical_channel_name: "example",
    transfer_frame_length: TRANSFER_FRAME_LENGTH,
    transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER,
    valid_spacecraft_identifiers: &[SPACECRAFT_IDENTIFIER],
    presence_of_frame_error_control: true,
};

const MASTER_CHANNEL: MasterChannelManagedParameters<'static> = MasterChannelManagedParameters {
    spacecraft_identifier: SPACECRAFT_IDENTIFIER,
    valid_virtual_channel_identifiers: &[VIRTUAL_CHANNEL_IDENTIFIER],
    master_channel_frame_secondary_header_length: None,
    presence_of_master_channel_operational_control_field: false,
};

const PACKET_TRANSFER: PacketTransferManagedParameters<'static> = PacketTransferManagedParameters {
    valid_packet_version_numbers: &[PACKET_VERSION_NUMBER],
    maximum_packet_length: MAXIMUM_PACKET_LENGTH,
    incomplete_packets_required: false,
    idle_packet: IdlePacket::SpacePacket,
};

const VIRTUAL_CHANNEL: VirtualChannelManagedParameters<'static> = VirtualChannelManagedParameters {
    spacecraft_identifier: SPACECRAFT_IDENTIFIER,
    virtual_channel_identifier: VIRTUAL_CHANNEL_IDENTIFIER,
    data_field_content: DataFieldContent::Packets(PACKET_TRANSFER),
    virtual_channel_frame_secondary_header_length: None,
    presence_of_virtual_channel_operational_control_field: false,
    space_data_link_security: None,
};

fn run() -> Result<(), &'static str> {
    let master_channel_identifier = match MasterChannelIdentifier::new(TRANSFER_FRAME_VERSION_NUMBER, SPACECRAFT_IDENTIFIER) {
        Ok(master_channel_identifier) => master_channel_identifier,
        Err(_) => return Err("invalid master channel identifier"),
    };

    let global_virtual_channel_identifier = match GlobalVirtualChannelIdentifier::new(master_channel_identifier, VIRTUAL_CHANNEL_IDENTIFIER) {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(_) => return Err("invalid global virtual channel identifier"),
    };

    // Sending end.
    let mut packet_processing_buffer = [0u8; TRANSFER_FRAME_DATA_FIELD_LENGTH];
    let mut virtual_channel_generation_buffer = [0u8; TRANSFER_FRAME_LENGTH];
    let mut master_channel_generation_buffer = [0u8; TRANSFER_FRAME_LENGTH];
    let mut all_frames_generation_buffer = [0u8; TRANSFER_FRAME_LENGTH];

    let mut packet_processing_functions = match PacketProcessingFunction::new(global_virtual_channel_identifier, PACKET_TRANSFER, &mut packet_processing_buffer) {
        Ok(packet_processing_function) => [packet_processing_function],
        Err(_) => return Err("invalid packet processing function"),
    };

    let mut virtual_channel_generation_functions = match VirtualChannelGenerationFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, VIRTUAL_CHANNEL, NoSpaceDataLinkSecurity, &mut virtual_channel_generation_buffer) {
        Ok(virtual_channel_generation_function) => [virtual_channel_generation_function],
        Err(_) => return Err("invalid virtual channel generation function"),
    };

    let mut virtual_channel_multiplexing_functions = match VirtualChannelMultiplexingFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, None, &mut []) {
        Ok(virtual_channel_multiplexing_function) => [virtual_channel_multiplexing_function],
        Err(_) => return Err("invalid virtual channel multiplexing function"),
    };

    let mut master_channel_generation_functions = match MasterChannelGenerationFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, &mut master_channel_generation_buffer) {
        Ok(master_channel_generation_function) => [master_channel_generation_function],
        Err(_) => return Err("invalid master channel generation function"),
    };

    let all_frames_generation_function = match AllFramesGenerationFunction::new(PHYSICAL_CHANNEL, &mut all_frames_generation_buffer) {
        Ok(all_frames_generation_function) => all_frames_generation_function,
        Err(_) => return Err("invalid all frames generation function"),
    };

    // A single Master Channel needs no Master Channel Multiplexing Function.
    let mut sending_end = SendingEnd::new(&mut packet_processing_functions, &mut virtual_channel_generation_functions, &mut virtual_channel_multiplexing_functions, &mut master_channel_generation_functions, None, all_frames_generation_function);

    // Receiving end.
    let mut packet_extraction_buffer = [0u8; MAXIMUM_PACKET_LENGTH];

    let all_frames_reception_function = match AllFramesReceptionFunction::new(PHYSICAL_CHANNEL) {
        Ok(all_frames_reception_function) => all_frames_reception_function,
        Err(_) => return Err("invalid all frames reception function"),
    };

    let mut master_channel_reception_functions = match MasterChannelReceptionFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL) {
        Ok(master_channel_reception_function) => [master_channel_reception_function],
        Err(_) => return Err("invalid master channel reception function"),
    };

    let mut virtual_channel_demultiplexing_functions = match VirtualChannelDemultiplexingFunction::new(MASTER_CHANNEL, &mut []) {
        Ok(virtual_channel_demultiplexing_function) => [virtual_channel_demultiplexing_function],
        Err(_) => return Err("invalid virtual channel demultiplexing function"),
    };

    let mut virtual_channel_reception_functions = match VirtualChannelReceptionFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, VIRTUAL_CHANNEL, NoSpaceDataLinkSecurity) {
        Ok(virtual_channel_reception_function) => [virtual_channel_reception_function],
        Err(_) => return Err("invalid virtual channel reception function"),
    };

    let mut packet_extraction_functions = match PacketExtractionFunction::new(global_virtual_channel_identifier, PACKET_TRANSFER, SpacePacketAndEncapsulationPacket, &mut packet_extraction_buffer) {
        Ok(packet_extraction_function) => [packet_extraction_function],
        Err(_) => return Err("invalid packet extraction function"),
    };

    let mut receiving_end = ReceivingEnd::new(all_frames_reception_function, None, &mut master_channel_reception_functions, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut packet_extraction_functions);

    // VCP.request
    let virtual_channel_packet_request = VirtualChannelPacketRequest {
        packet: SPACE_PACKET.as_slice(),
        global_virtual_channel_identifier,
        packet_version_number: PACKET_VERSION_NUMBER,
    };

    // The Space Packet does not fill the Transfer Frame Data Field, so no Transfer Frame is returned.
    let mut channel_coding_requests = match sending_end.virtual_channel_packet_request(&virtual_channel_packet_request) {
        Ok(channel_coding_requests) => channel_coding_requests,
        Err(_) => return Err("virtual channel packet request failed"),
    };

    match channel_coding_requests.poll() {
        Ok(None) => (),
        Ok(Some(_)) => return Err("unexpected transfer frame"),
        Err(_) => return Err("virtual channel packet request failed"),
    }

    // Releasing the Transfer Frame fills the remainder of the Transfer Frame Data Field with an Idle Packet.
    let mut transfer_frame = [0u8; TRANSFER_FRAME_LENGTH];
    let mut transfer_frames = 0;
    let mut channel_coding_requests = sending_end.release();

    loop {
        match channel_coding_requests.poll() {
            Ok(Some(channel_coding_request)) => {
                println!("transferring_a_packet_over_a_virtual_channel: channel coding request {:02X?}", channel_coding_request.transfer_frame);

                if channel_coding_request.transfer_frame.len() != TRANSFER_FRAME_LENGTH {
                    return Err("unexpected transfer frame length");
                }

                transfer_frame.copy_from_slice(channel_coding_request.transfer_frame);
                transfer_frames += 1;
            },
            Ok(None) => break,
            Err(_) => return Err("release failed"),
        }
    }

    if transfer_frames != 1 {
        return Err("unexpected transfer frame count");
    }

    // VCP.indication: the Idle Packet is discarded.
    let mut packets = 0;

    let mut receiving_end_indications = match receiving_end.receive(&mut transfer_frame) {
        Ok(receiving_end_indications) => receiving_end_indications,
        Err(_) => return Err("transfer frame reception failed"),
    };

    loop {
        match receiving_end_indications.poll() {
            Ok(Some(Indication::VirtualChannelPacketIndication(virtual_channel_packet_indication))) => {
                println!("transferring_a_packet_over_a_virtual_channel: VCP.indication {:02X?}, {:?}, {:?}", virtual_channel_packet_indication.packet, virtual_channel_packet_indication.global_virtual_channel_identifier, virtual_channel_packet_indication.packet_quality_indicator);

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
            Err(_) => return Err("transfer frame reception failed"),
        }
    }

    if packets != 1 {
        return Err("unexpected packet count");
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
