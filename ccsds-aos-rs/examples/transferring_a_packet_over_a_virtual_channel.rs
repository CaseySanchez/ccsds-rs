//! Transfers a Space Packet over a Virtual Channel through the sync sending end and receiving end: the sending end fills the M_PDU Packet Zone and returns a Transfer Frame when it is released, and the receiving end extracts the Packet and discards the Idle Packet that fills the remainder.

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

const TRANSFER_FRAME_LENGTH: usize = 32;
// The Transfer Frame Data Field is the Transfer Frame less the 6-octet Transfer Frame Primary Header and the 2-octet Frame Error Control Field.
const TRANSFER_FRAME_DATA_FIELD_LENGTH: usize = TRANSFER_FRAME_LENGTH - 6 - 2;
const MAXIMUM_PACKET_LENGTH: usize = 64;
const TRANSFER_FRAME_VERSION_NUMBER: u8 = 1;
const SPACECRAFT_IDENTIFIER: u16 = 1;
const VIRTUAL_CHANNEL_IDENTIFIER: u8 = 0;
const IDLE_PATTERN: [u8; 2] = [0x55, 0xAA];
const SPACE_PACKET: [u8; 8] = [0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB];

// Managed parameters: 32-octet Transfer Frames on spacecraft 1, whose Virtual Channel 0 carries Space Packets.
const PHYSICAL_CHANNEL: PhysicalChannelManagedParameters<'static> = PhysicalChannelManagedParameters {
    physical_channel_name: "example",
    transfer_frame_length: TRANSFER_FRAME_LENGTH,
    transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER,
    valid_spacecraft_identifiers: &[SPACECRAFT_IDENTIFIER],
    presence_of_frame_header_error_control: false,
    presence_of_insert_zone: false,
    insert_zone_length: 0,
    presence_of_frame_error_control: true,
};

const MASTER_CHANNEL: MasterChannelManagedParameters<'static> = MasterChannelManagedParameters {
    spacecraft_identifier: SPACECRAFT_IDENTIFIER,
    valid_virtual_channel_identifiers: &[VIRTUAL_CHANNEL_IDENTIFIER],
};

const PACKET_TRANSFER: PacketTransferManagedParameters<'static> = PacketTransferManagedParameters {
    valid_packet_version_numbers: &[0],
    maximum_packet_length: MAXIMUM_PACKET_LENGTH,
    incomplete_packets_required: false,
    idle_packet: IdlePacket::SpacePacket,
};

const VIRTUAL_CHANNEL: VirtualChannelManagedParameters<'static> = VirtualChannelManagedParameters {
    spacecraft_identifier: SPACECRAFT_IDENTIFIER,
    virtual_channel_identifier: VIRTUAL_CHANNEL_IDENTIFIER,
    data_field_content: DataFieldContent::MultiplexingProtocolDataUnit { packet_transfer: PACKET_TRANSFER, idle_pattern: &IDLE_PATTERN },
    presence_of_virtual_channel_operational_control_field: false,
    space_data_link_security: None,
};

fn global_virtual_channel_identifier() -> Result<GlobalVirtualChannelIdentifier, &'static str> {
    let master_channel_identifier = match MasterChannelIdentifier::new(TRANSFER_FRAME_VERSION_NUMBER, SPACECRAFT_IDENTIFIER) {
        Ok(master_channel_identifier) => master_channel_identifier,
        Err(_) => return Err("invalid master channel identifier"),
    };

    match GlobalVirtualChannelIdentifier::new(master_channel_identifier, VIRTUAL_CHANNEL_IDENTIFIER) {
        Ok(global_virtual_channel_identifier) => Ok(global_virtual_channel_identifier),
        Err(_) => Err("invalid global virtual channel identifier"),
    }
}

fn run() -> Result<(), &'static str> {
    let global_virtual_channel_identifier = match global_virtual_channel_identifier() {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(error) => return Err(error),
    };

    // Sending end. The packet buffer is the length of the Transfer Frame Data Field.
    let mut packet_processing_buffer = [0u8; TRANSFER_FRAME_DATA_FIELD_LENGTH];
    let mut virtual_channel_generation_buffer = [0u8; TRANSFER_FRAME_LENGTH];
    let mut all_frames_generation_buffer = [0u8; TRANSFER_FRAME_LENGTH];

    let packet_processing_function = match PacketProcessingFunction::new(global_virtual_channel_identifier, PACKET_TRANSFER, &IDLE_PATTERN, &mut packet_processing_buffer) {
        Ok(packet_processing_function) => packet_processing_function,
        Err(_) => return Err("invalid packet processing function"),
    };

    let virtual_channel_generation_function = match VirtualChannelGenerationFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, VIRTUAL_CHANNEL, ReplayFlag::RealtimeTransferFrame, VirtualChannelFrameCountCycleUseFlag::NotUsed, NoSpaceDataLinkSecurity, &mut virtual_channel_generation_buffer) {
        Ok(virtual_channel_generation_function) => virtual_channel_generation_function,
        Err(_) => return Err("invalid virtual channel generation function"),
    };

    let virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, false, &mut []) {
        Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
        Err(_) => return Err("invalid virtual channel multiplexing function"),
    };

    let all_frames_generation_function = match AllFramesGenerationFunction::new(PHYSICAL_CHANNEL, &mut all_frames_generation_buffer) {
        Ok(all_frames_generation_function) => all_frames_generation_function,
        Err(_) => return Err("invalid all frames generation function"),
    };

    let mut packet_processing_functions = [packet_processing_function];
    let mut virtual_channel_generation_functions = [virtual_channel_generation_function];
    let mut virtual_channel_multiplexing_functions = [virtual_channel_multiplexing_function];

    let mut sending_end = match SendingEnd::new(&mut packet_processing_functions, &mut [], &mut virtual_channel_generation_functions, &mut virtual_channel_multiplexing_functions, None, all_frames_generation_function, &[], &[]) {
        Ok(sending_end) => sending_end,
        Err(_) => return Err("invalid sending end"),
    };

    // Receiving end.
    let mut packet_extraction_buffer = [0u8; MAXIMUM_PACKET_LENGTH];

    let all_frames_reception_function = match AllFramesReceptionFunction::new(PHYSICAL_CHANNEL) {
        Ok(all_frames_reception_function) => all_frames_reception_function,
        Err(_) => return Err("invalid all frames reception function"),
    };

    let virtual_channel_demultiplexing_function = match VirtualChannelDemultiplexingFunction::new(MASTER_CHANNEL, &mut []) {
        Ok(virtual_channel_demultiplexing_function) => virtual_channel_demultiplexing_function,
        Err(_) => return Err("invalid virtual channel demultiplexing function"),
    };

    let virtual_channel_reception_function = match VirtualChannelReceptionFunction::new(PHYSICAL_CHANNEL, MASTER_CHANNEL, VIRTUAL_CHANNEL, NoSpaceDataLinkSecurity) {
        Ok(virtual_channel_reception_function) => virtual_channel_reception_function,
        Err(_) => return Err("invalid virtual channel reception function"),
    };

    let packet_extraction_function = match PacketExtractionFunction::new(global_virtual_channel_identifier, PACKET_TRANSFER, SpacePacketAndEncapsulationPacket, &mut packet_extraction_buffer) {
        Ok(packet_extraction_function) => packet_extraction_function,
        Err(_) => return Err("invalid packet extraction function"),
    };

    let mut virtual_channel_demultiplexing_functions = [virtual_channel_demultiplexing_function];
    let mut virtual_channel_reception_functions = [virtual_channel_reception_function];
    let mut packet_extraction_functions = [packet_extraction_function];

    let mut receiving_end = match ReceivingEnd::new(all_frames_reception_function, None, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut packet_extraction_functions, &mut []) {
        Ok(receiving_end) => receiving_end,
        Err(_) => return Err("invalid receiving end"),
    };

    // VCP.request: the Packet does not fill a Transfer Frame, so the sending end returns no Transfer Frame.
    let virtual_channel_packet_request = VirtualChannelPacketRequest::new(SPACE_PACKET.as_slice(), global_virtual_channel_identifier, 0);

    let mut channel_coding_requests = match sending_end.virtual_channel_packet_request(&virtual_channel_packet_request) {
        Ok(channel_coding_requests) => channel_coding_requests,
        Err(_) => return Err("virtual channel packet request failed"),
    };

    match channel_coding_requests.poll() {
        Ok(None) => (),
        Ok(Some(_)) => return Err("unexpected transfer frame"),
        Err(_) => return Err("virtual channel packet request failed"),
    }

    // Releasing the M_PDU Packet Zone returns the Transfer Frame for the channel coding sublayer.
    let mut transfer_frame = [0u8; TRANSFER_FRAME_LENGTH];
    let mut transfer_frames = 0;
    let mut channel_coding_requests = sending_end.release();

    loop {
        match channel_coding_requests.poll() {
            Ok(Some(channel_coding_request)) => {
                println!("transferring_a_packet_over_a_virtual_channel: Transfer Frame {:02X?}", channel_coding_request.transfer_frame);

                transfer_frame.copy_from_slice(channel_coding_request.transfer_frame);
                transfer_frames += 1;
            },
            Ok(None) => break,
            Err(_) => return Err("release failed"),
        }
    }

    if transfer_frames != 1 {
        return Err("unexpected number of transfer frames");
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
                println!("transferring_a_packet_over_a_virtual_channel: VCP.indication {:02X?}, {:?}", virtual_channel_packet_indication.packet, virtual_channel_packet_indication.global_virtual_channel_identifier);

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
