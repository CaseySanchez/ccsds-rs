//! Routes received Space Packets by APID through the sync receiving end and reads each PACKET.indication and OCTET_STRING.indication.

use ccsds_spp_rs::protocol_data_unit::space_packet::space_packet::SpacePacket;
use ccsds_spp_rs::service::octet_string_service::DataLossIndicator;
use ccsds_spp_rs::service::receiving_end::receiving_end::Indication;
use ccsds_spp_rs::service::receiving_end::receiving_end::PacketExtractionFunction;
use ccsds_spp_rs::service::receiving_end::receiving_end::PacketReceptionFunction;
use ccsds_spp_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_spp_rs::service::receiving_end::receiving_end::ServiceAccessPoint;

// APID 0x123 is served by the Packet Service and APID 0x124 by the Octet String Service.
const SERVICE_ACCESS_POINTS: [ServiceAccessPoint; 2] = [
    ServiceAccessPoint::PacketService { application_process_identifier: 0x123 },
    ServiceAccessPoint::OctetStringService { application_process_identifier: 0x124 },
];

// Space Packets received from the underlying subnetwork.
const SPACE_PACKETS: [&[u8]; 2] = [&[0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xCA, 0xFE], &[0x01, 0x24, 0xC0, 0x00, 0x00, 0x03, 0xDE, 0xAD, 0xBE, 0xEF]];

fn run() -> Result<(), &'static str> {
    // One Packet Extraction Function per APID served by the Octet String Service, generating the Data Loss Indicator.
    let mut packet_extraction_functions = match PacketExtractionFunction::new(0x124, true) {
        Ok(packet_extraction_function) => [packet_extraction_function],
        Err(_) => return Err("invalid packet extraction function"),
    };

    let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);

    for space_packet in SPACE_PACKETS {
        // Each indication borrows from the received octets.
        match receiving_end.receive(space_packet) {
            Ok(Indication::PacketIndication(packet_indication)) => {
                // PACKET.indication carries the Space Packet, which the user reads through the `SpacePacket` view.
                let space_packet = match SpacePacket::new(packet_indication.space_packet) {
                    Ok(space_packet) => space_packet,
                    Err(_) => return Err("invalid space packet"),
                };

                let secondary_header_flag = space_packet.packet_primary_header().packet_identification().secondary_header_flag();

                let user_data_field = match space_packet.packet_data_field().user_data_field(secondary_header_flag, 0, 0) {
                    Ok(Some(user_data_field)) => user_data_field,
                    Ok(None) => return Err("missing user data field"),
                    Err(_) => return Err("invalid user data field"),
                };

                println!("receiving_end: PACKET.indication APID {:#05X}, User Data Field {:02X?}", packet_indication.application_process_identifier, user_data_field.buffer());

                if packet_indication.application_process_identifier != 0x123 || user_data_field.buffer() != [0xCA, 0xFE] {
                    return Err("unexpected packet indication");
                }
            },
            Ok(Indication::OctetStringIndication(octet_string_indication)) => {
                // OCTET_STRING.indication carries the Packet Data Field of the Space Packet.
                println!("receiving_end: OCTET_STRING.indication APID {:#05X}, {:02X?}, {:?}", octet_string_indication.application_process_identifier, octet_string_indication.octet_string, octet_string_indication.data_loss_indicator);

                if octet_string_indication.application_process_identifier != 0x124 || octet_string_indication.octet_string != [0xDE, 0xAD, 0xBE, 0xEF] || octet_string_indication.data_loss_indicator != Some(DataLossIndicator::NoDataLost) {
                    return Err("unexpected octet string indication");
                }
            },
            Err(_) => return Err("packet reception failed"),
        }
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("receiving_end: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("receiving_end: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
