//! Assembles an OCTET_STRING.request into a Space Packet with the sync sending end and reads it back through the `SpacePacket` view.

use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;
use ccsds_spp_rs::service::octet_string_service::octet_string_request::PacketType;
use ccsds_spp_rs::service::octet_string_service::octet_string_request::SecondaryHeaderIndicator;
use ccsds_spp_rs::service::sending_end::sending_end::OctetStringRequest;
use ccsds_spp_rs::service::sending_end::sending_end::PacketAssemblyFunction;
use ccsds_spp_rs::service::sending_end::sending_end::PacketTransferFunction;
use ccsds_spp_rs::service::sending_end::sending_end::SendingEnd;

const SPACE_PACKET_BUFFER_LENGTH: usize = 1024;
const APPLICATION_PROCESS_IDENTIFIER: u16 = 0x124;
const OCTET_STRING: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];

fn run() -> Result<(), &'static str> {
    // One Packet Assembly Function per APID served by the Octet String Service.
    let mut packet_assembly_functions = match PacketAssemblyFunction::new(APPLICATION_PROCESS_IDENTIFIER, SPACE_PACKET_BUFFER_LENGTH, 0) {
        Ok(packet_assembly_function) => [packet_assembly_function],
        Err(_) => return Err("invalid packet assembly function"),
    };

    let packet_transfer_function = match PacketTransferFunction::new(SPACE_PACKET_BUFFER_LENGTH) {
        Ok(packet_transfer_function) => packet_transfer_function,
        Err(_) => return Err("invalid packet transfer function"),
    };

    let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function);

    // OCTET_STRING.request
    let octet_string_request = match OctetStringRequest::new(OCTET_STRING.as_slice(), APPLICATION_PROCESS_IDENTIFIER, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None) {
        Ok(octet_string_request) => octet_string_request,
        Err(_) => return Err("invalid octet string request"),
    };

    // The Space Packet is assembled into a caller-supplied buffer and returned as a `SpacePacket` view of it.
    let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

    let space_packet = match sending_end.octet_string_request(&octet_string_request, &mut buffer) {
        Ok(space_packet) => space_packet,
        Err(_) => return Err("octet string request failed"),
    };

    let packet_primary_header = space_packet.packet_primary_header();
    let packet_identification = packet_primary_header.packet_identification();
    let packet_sequence_control = packet_primary_header.packet_sequence_control();

    println!("octet_string_service: Space Packet {:02X?}", space_packet.buffer());

    if packet_identification.application_process_identifier() != APPLICATION_PROCESS_IDENTIFIER {
        return Err("unexpected application process identifier");
    }

    if packet_identification.packet_type() != PacketType::Telemetry {
        return Err("unexpected packet type");
    }

    if packet_sequence_control.sequence_flags() != SequenceFlags::Unsegmented {
        return Err("unexpected sequence flags");
    }

    if packet_sequence_control.packet_sequence_count_or_packet_name() != 0 {
        return Err("unexpected packet sequence count");
    }

    if space_packet.packet_data_field().buffer() != OCTET_STRING {
        return Err("unexpected packet data field");
    }

    // The raw octets `space_packet.buffer()` go to the underlying subnetwork.
    if space_packet.buffer().len() != 10 {
        return Err("unexpected space packet length");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("octet_string_service: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("octet_string_service: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
