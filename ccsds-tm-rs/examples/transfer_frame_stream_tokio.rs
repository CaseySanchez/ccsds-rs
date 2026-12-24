//! Transfers Space Packets through the `ccsds-tm-rs` async wrappers in fixed-length TM Transfer Frames over a tokio byte stream, framed by `FixedLengthFraming` and adapted through `embedded-io-adapters`, on a tokio current-thread runtime.

use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::framing::FixedLengthFraming;
use ccsds_io_rs::stream::deliver::StreamDeliver;
use ccsds_io_rs::stream::receive::StreamReceive;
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
use ccsds_tm_rs::service::receiving_end::AsyncReceivingEndError;
use ccsds_tm_rs::service::receiving_end::Indication;
use ccsds_tm_rs::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
use ccsds_tm_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_tm_rs::service::sending_end::async_sending_end::AsyncSendingEnd;
use ccsds_tm_rs::service::sending_end::sending_end::SendingEnd;
use ccsds_tm_rs::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;
use embedded_io_adapters::tokio_1::FromTokio;
use tokio::io::DuplexStream;

const TRANSFER_FRAME_LENGTH: usize = 32;
// The Transfer Frame Data Field is the Transfer Frame less the 6-octet Transfer Frame Primary Header and the 2-octet Frame Error Control Field.
const TRANSFER_FRAME_DATA_FIELD_LENGTH: usize = TRANSFER_FRAME_LENGTH - 6 - 2;
const STREAM_BUFFER_LENGTH: usize = 16;
const MAXIMUM_PACKET_LENGTH: usize = 64;
const TRANSFER_FRAME_VERSION_NUMBER: u8 = 0;
const SPACECRAFT_IDENTIFIER: u16 = 1;
const VIRTUAL_CHANNEL_IDENTIFIER: u8 = 0;
const PACKET_VERSION_NUMBER: u8 = 0;
// Three Space Packets fill the first Transfer Frame Data Field; the fourth is released in the second Transfer Frame.
const SPACE_PACKETS: [[u8; 8]; 4] = [[0x00, 0x02, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD], [0x00, 0x02, 0xC0, 0x01, 0x00, 0x01, 0xBE, 0xEF], [0x00, 0x02, 0xC0, 0x02, 0x00, 0x01, 0xCA, 0xFE], [0x00, 0x02, 0xC0, 0x03, 0x00, 0x01, 0xF0, 0x0D]];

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

/// Checks each VCP.indication against the next Space Packet sent.
struct PacketUser {
    global_virtual_channel_identifier: GlobalVirtualChannelIdentifier,
    packets: usize,
}

impl ErrorType for PacketUser {
    type Error = &'static str;
}

impl<'a> Deliver<Indication<'a>> for PacketUser {
    async fn deliver(&mut self, indication: Indication<'a>) -> Result<(), Self::Error> {
        let virtual_channel_packet_indication = match indication {
            Indication::VirtualChannelPacketIndication(virtual_channel_packet_indication) => virtual_channel_packet_indication,
            _ => return Err("unexpected indication"),
        };

        println!("transfer_frame_stream_tokio: VCP.indication {:02X?}, {:?}", virtual_channel_packet_indication.packet, virtual_channel_packet_indication.packet_quality_indicator);

        match SPACE_PACKETS.get(self.packets) {
            Some(space_packet) if virtual_channel_packet_indication.packet == space_packet => (),
            _ => return Err("unexpected packet"),
        }

        if virtual_channel_packet_indication.global_virtual_channel_identifier != self.global_virtual_channel_identifier {
            return Err("unexpected global virtual channel identifier");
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

async fn send(stream: DuplexStream) -> Result<(), &'static str> {
    let global_virtual_channel_identifier = match global_virtual_channel_identifier() {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(error) => return Err(error),
    };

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

    let sending_end = SendingEnd::new(&mut packet_processing_functions, &mut virtual_channel_generation_functions, &mut virtual_channel_multiplexing_functions, &mut master_channel_generation_functions, None, all_frames_generation_function);
    let mut async_sending_end = AsyncSendingEnd::new(sending_end, StreamDeliver::new(FromTokio::new(stream)));

    for space_packet in &SPACE_PACKETS {
        let virtual_channel_packet_request = VirtualChannelPacketRequest {
            packet: space_packet.as_slice(),
            global_virtual_channel_identifier,
            packet_version_number: PACKET_VERSION_NUMBER,
        };

        if async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request).await.is_err() {
            return Err("virtual channel packet request failed");
        }
    }

    if async_sending_end.release().await.is_err() {
        return Err("release failed");
    }

    Ok(())
}

async fn receive(stream: DuplexStream) -> Result<(), &'static str> {
    let global_virtual_channel_identifier = match global_virtual_channel_identifier() {
        Ok(global_virtual_channel_identifier) => global_virtual_channel_identifier,
        Err(error) => return Err(error),
    };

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

    let fixed_length_framing = match FixedLengthFraming::new(TRANSFER_FRAME_LENGTH) {
        Ok(fixed_length_framing) => fixed_length_framing,
        Err(_) => return Err("invalid fixed length framing"),
    };

    let stream_receive = match StreamReceive::<_, _, TRANSFER_FRAME_LENGTH>::new(FromTokio::new(stream), fixed_length_framing) {
        Ok(stream_receive) => stream_receive,
        Err(_) => return Err("invalid stream buffer length"),
    };

    let receiving_end = ReceivingEnd::new(all_frames_reception_function, None, &mut master_channel_reception_functions, &mut virtual_channel_demultiplexing_functions, &mut virtual_channel_reception_functions, &mut packet_extraction_functions);
    let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, stream_receive, PacketUser { global_virtual_channel_identifier, packets: 0 });
    let mut buffer = [0u8; TRANSFER_FRAME_LENGTH];

    while async_receiving_end.user().packets < SPACE_PACKETS.len() {
        match async_receiving_end.receive(&mut buffer).await {
            Ok(()) => (),
            Err(AsyncReceivingEndError::UserError(user_error)) => return Err(user_error),
            Err(_) => return Err("receive failed"),
        }
    }

    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let (sending_stream, receiving_stream) = tokio::io::duplex(STREAM_BUFFER_LENGTH);

    let passed = match tokio::join!(send(sending_stream), receive(receiving_stream)) {
        (Ok(()), Ok(())) => true,
        (send_result, receive_result) => {
            println!("transfer_frame_stream_tokio: FAILED: send {send_result:?}, receive {receive_result:?}");

            false
        },
    };

    if passed {
        println!("transfer_frame_stream_tokio: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
