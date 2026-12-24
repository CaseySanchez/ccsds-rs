//! Encapsulates an ENCAPSULATION.request into an Encapsulation Packet with the sync sending end.

use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
use ccsds_epp_rs::service::sending_end::sending_end::EncapsulationFunction;
use ccsds_epp_rs::service::sending_end::sending_end::EncapsulationRequest;
use ccsds_epp_rs::service::sending_end::sending_end::SendingEnd;

const ENCAPSULATION_PACKET_BUFFER_LENGTH: usize = 34;
const MINIMUM_DATA_UNIT_LENGTH: u64 = 1;
const MAXIMUM_DATA_UNIT_LENGTH: u64 = 32;
const SPACE_DATA_LINK_PROTOCOL_CHANNEL: u16 = 0x2A;
const ENCAPSULATION_PROTOCOL_IDENTIFIER: u8 = 0b010;
const DATA_UNIT: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];
const ENCAPSULATION_PACKET: [u8; 6] = [0xE9, 0x06, 0xDE, 0xAD, 0xBE, 0xEF];

fn run() -> Result<(), &'static str> {
    // Data Units of 1 to 32 octets in Encapsulation Packets with a one-octet Packet Length field, for Encapsulation Protocol ID 2.
    let encapsulation_function = match EncapsulationFunction::new(LengthOfLength::OneOctet, MINIMUM_DATA_UNIT_LENGTH, MAXIMUM_DATA_UNIT_LENGTH, &[ENCAPSULATION_PROTOCOL_IDENTIFIER], &[]) {
        Ok(encapsulation_function) => encapsulation_function,
        Err(_) => return Err("invalid encapsulation function"),
    };

    let sending_end = SendingEnd::new(encapsulation_function);

    // ENCAPSULATION.request for space data link protocol channel 0x2A.
    let encapsulation_request = match EncapsulationRequest::new(DATA_UNIT.as_slice(), SPACE_DATA_LINK_PROTOCOL_CHANNEL, ENCAPSULATION_PROTOCOL_IDENTIFIER, None, None) {
        Ok(encapsulation_request) => encapsulation_request,
        Err(_) => return Err("invalid encapsulation request"),
    };

    let mut buffer = [0u8; ENCAPSULATION_PACKET_BUFFER_LENGTH];

    let encapsulation_packet = match sending_end.encapsulation_request(&encapsulation_request, &mut buffer) {
        Ok(encapsulation_packet) => encapsulation_packet,
        Err(_) => return Err("encapsulation request failed"),
    };

    // The caller passes the Encapsulation Packet to the space data link protocol.
    println!("sending_end: Encapsulation Packet {:02X?}, channel {:#04X}", encapsulation_packet.buffer(), encapsulation_request.space_data_link_protocol_channel);

    if encapsulation_packet.buffer() != ENCAPSULATION_PACKET {
        return Err("unexpected encapsulation packet");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("sending_end: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("sending_end: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
