//! Writes a complete Space Packet through `SpacePacketMut` and passes it as a PACKET.request through the sync sending end.

use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::PACKET_PRIMARY_HEADER_LENGTH;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::PacketVersionNumber;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_identification::SecondaryHeaderFlag;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_sequence_control::SequenceFlags;
use ccsds_spp_rs::protocol_data_unit::space_packet::space_packet_mut::SpacePacketMut;
use ccsds_spp_rs::service::sending_end::sending_end::PacketRequest;
use ccsds_spp_rs::service::sending_end::sending_end::PacketTransferFunction;
use ccsds_spp_rs::service::sending_end::sending_end::SendingEnd;

const MAXIMUM_PACKET_LENGTH: usize = 1024;
const APPLICATION_PROCESS_IDENTIFIER: u16 = 0x123;
const USER_DATA: [u8; 2] = [0xCA, 0xFE];

/// CCSDS 133.0-B-2 - 3.3.2.4 QoS Requirement
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QualityOfServiceRequirement {
    Expedited,
}

fn write_space_packet(buffer: &mut [u8]) -> Result<(), &'static str> {
    let mut space_packet = match SpacePacketMut::new(buffer) {
        Ok(space_packet) => space_packet,
        Err(_) => return Err("invalid space packet"),
    };

    let mut packet_primary_header = space_packet.packet_primary_header_mut();

    if packet_primary_header.set_packet_version_number(PacketVersionNumber::Version1).is_err() {
        return Err("invalid packet version number");
    }

    let mut packet_identification = packet_primary_header.packet_identification_mut();

    packet_identification.set_packet_type(PacketType::Telemetry);
    packet_identification.set_secondary_header_flag(SecondaryHeaderFlag::Absent);

    if packet_identification.set_application_process_identifier(APPLICATION_PROCESS_IDENTIFIER).is_err() {
        return Err("invalid application process identifier");
    }

    let mut packet_sequence_control = packet_primary_header.packet_sequence_control_mut();

    packet_sequence_control.set_sequence_flags(SequenceFlags::Unsegmented);

    if packet_sequence_control.set_packet_sequence_count_or_packet_name(0).is_err() {
        return Err("invalid packet sequence count");
    }

    // The Packet Data Length is one fewer than the number of octets in the Packet Data Field.
    packet_primary_header.set_packet_data_length(1);

    match space_packet.packet_data_field_mut().user_data_field_mut(SecondaryHeaderFlag::Absent, 0, 0) {
        Ok(Some(mut user_data_field)) => user_data_field.buffer_mut().copy_from_slice(&USER_DATA),
        Ok(None) => return Err("missing user data field"),
        Err(_) => return Err("invalid user data field"),
    }

    Ok(())
}

fn run() -> Result<(), &'static str> {
    let packet_transfer_function = match PacketTransferFunction::new(MAXIMUM_PACKET_LENGTH) {
        Ok(packet_transfer_function) => packet_transfer_function,
        Err(_) => return Err("invalid packet transfer function"),
    };

    // The Packet Service uses no Packet Assembly Functions.
    let mut sending_end = SendingEnd::new(&mut [], packet_transfer_function);
    let mut buffer = [0u8; PACKET_PRIMARY_HEADER_LENGTH + USER_DATA.len()];

    if let Err(error) = write_space_packet(&mut buffer) {
        return Err(error);
    }

    // PACKET.request: `new` validates the octets through the `SpacePacket` view.
    let packet_request = match PacketRequest::new(buffer.as_slice(), APPLICATION_PROCESS_IDENTIFIER, Some(QualityOfServiceRequirement::Expedited)) {
        Ok(packet_request) => packet_request,
        Err(_) => return Err("invalid packet request"),
    };

    // The request is returned unchanged once the Packet Transfer Function accepts it.
    let packet_request = match sending_end.packet_request(packet_request) {
        Ok(packet_request) => packet_request,
        Err(_) => return Err("packet request failed"),
    };

    println!("packet_service: PACKET.request {:02X?}, {:?}", packet_request.space_packet, packet_request.quality_of_service_requirement);

    if packet_request.space_packet != [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xCA, 0xFE] {
        return Err("unexpected space packet");
    }

    if packet_request.quality_of_service_requirement != Some(QualityOfServiceRequirement::Expedited) {
        return Err("unexpected quality of service requirement");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("packet_service: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("packet_service: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
