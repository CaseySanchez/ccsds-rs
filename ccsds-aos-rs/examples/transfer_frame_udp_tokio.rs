//! Transfers Space Packets over a Virtual Channel through the `ccsds-aos-rs` async wrappers over two `ccsds-io-rs` UDP links on loopback, one AOS Transfer Frame per datagram, on a tokio current-thread runtime.

use std::net::SocketAddr;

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
use ccsds_aos_rs::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
use ccsds_aos_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_aos_rs::service::sending_end::async_sending_end::AsyncSendingEnd;
use ccsds_aos_rs::service::sending_end::sending_end::SendingEnd;
use ccsds_aos_rs::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::tokio::udp::UdpLink;
use tokio::net::UdpSocket;

const TRANSFER_FRAME_LENGTH: usize = 32;
// The Transfer Frame Data Field is the Transfer Frame less the 6-octet Transfer Frame Primary Header and the 2-octet Frame Error Control Field.
const TRANSFER_FRAME_DATA_FIELD_LENGTH: usize = TRANSFER_FRAME_LENGTH - 6 - 2;
const MAXIMUM_PACKET_LENGTH: usize = 64;
const TRANSFER_FRAME_VERSION_NUMBER: u8 = 1;
const SPACECRAFT_IDENTIFIER: u16 = 1;
const VIRTUAL_CHANNEL_IDENTIFIER: u8 = 0;
const IDLE_PATTERN: [u8; 2] = [0x55, 0xAA];
// The three Space Packets exceed one M_PDU Packet Zone, so the third spans two Transfer Frames.
const SPACE_PACKETS: [[u8; 8]; 3] = [[0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xAA, 0xBB], [0x00, 0x02, 0xC0, 0x01, 0x00, 0x01, 0xCC, 0xDD], [0x00, 0x02, 0xC0, 0x02, 0x00, 0x01, 0xEE, 0xFF]];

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PacketUserError {
    UnexpectedIndication,
}

/// Checks each VCP.indication against the Space Packets in the order they were sent.
struct PacketUser {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    packets: usize,
}

impl ErrorType for PacketUser {
    type Error = PacketUserError;
}

impl<'a> Deliver<Indication<'a>> for PacketUser {
    async fn deliver(&mut self, indication: Indication<'a>) -> Result<(), Self::Error> {
        let virtual_channel_packet_indication = match indication {
            Indication::VirtualChannelPacketIndication(virtual_channel_packet_indication) => virtual_channel_packet_indication,
            _ => return Err(PacketUserError::UnexpectedIndication),
        };

        println!("transfer_frame_udp_tokio: VCP.indication {:02X?}, {:?}", virtual_channel_packet_indication.packet, virtual_channel_packet_indication.global_virtual_channel_identifier);

        if SPACE_PACKETS.get(self.packets).map(|space_packet| space_packet.as_slice()) != Some(virtual_channel_packet_indication.packet) {
            return Err(PacketUserError::UnexpectedIndication);
        }

        if virtual_channel_packet_indication.global_virtual_channel_identifier != self.global_virtual_channel_identifier {
            return Err(PacketUserError::UnexpectedIndication);
        }

        self.packets += 1;

        Ok(())
    }
}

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

async fn send(udp_link: UdpLink) -> Result<(), &'static str> {
    let global_virtual_channel_identifier = match global_virtual_channel_identifier() {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(error) => return Err(error),
    };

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

    let sending_end = match SendingEnd::new(&mut packet_processing_functions, &mut [], &mut virtual_channel_generation_functions, &mut virtual_channel_multiplexing_functions, None, all_frames_generation_function, &[], &[]) {
        Ok(sending_end) => sending_end,
        Err(_) => return Err("invalid sending end"),
    };

    let mut async_sending_end = AsyncSendingEnd::new(sending_end, udp_link);

    for space_packet in &SPACE_PACKETS {
        let virtual_channel_packet_request = VirtualChannelPacketRequest::new(space_packet.as_slice(), global_virtual_channel_identifier, 0);

        if async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request).await.is_err() {
            return Err("virtual channel packet request failed");
        }
    }

    // Releasing the M_PDU Packet Zone delivers the Transfer Frame holding the end of the third Space Packet.
    if async_sending_end.release().await.is_err() {
        return Err("release failed");
    }

    Ok(())
}

async fn receive(udp_link: UdpLink) -> Result<(), &'static str> {
    let global_virtual_channel_identifier = match global_virtual_channel_identifier() {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(error) => return Err(error),
    };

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

    let receiving_end = match ReceivingEnd::new(all_frames_reception_function, None, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut packet_extraction_functions, &mut []) {
        Ok(receiving_end) => receiving_end,
        Err(_) => return Err("invalid receiving end"),
    };

    let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, udp_link, PacketUser { global_virtual_channel_identifier, packets: 0 });
    let mut buffer = [0u8; TRANSFER_FRAME_LENGTH];

    while async_receiving_end.user().packets < SPACE_PACKETS.len() {
        if async_receiving_end.receive(&mut buffer).await.is_err() {
            return Err("receive failed");
        }
    }

    Ok(())
}

async fn socket() -> Result<(UdpSocket, SocketAddr), &'static str> {
    let socket = match UdpSocket::bind(SocketAddr::from(([127, 0, 0, 1], 0))).await {
        Ok(socket) => socket,
        Err(_) => return Err("bind failed"),
    };

    match socket.local_addr() {
        Ok(local_address) => Ok((socket, local_address)),
        Err(_) => Err("no local address"),
    }
}

async fn run() -> Result<(), &'static str> {
    let (sending_socket, sending_address) = match socket().await {
        Ok(socket) => socket,
        Err(error) => return Err(error),
    };

    let (receiving_socket, receiving_address) = match socket().await {
        Ok(socket) => socket,
        Err(error) => return Err(error),
    };

    match tokio::join!(send(UdpLink::new(sending_socket, receiving_address)), receive(UdpLink::new(receiving_socket, sending_address))) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(error), _) => Err(error),
        (_, Err(error)) => Err(error),
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let passed = match run().await {
        Ok(()) => true,
        Err(error) => {
            println!("transfer_frame_udp_tokio: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("transfer_frame_udp_tokio: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
