//! De-encapsulates received Encapsulation Packets with the sync receiving end into an ENCAPSULATION.indication and discards an Encapsulation Idle Packet.

use ccsds_epp_rs::function::ServiceAccessPoint;
use ccsds_epp_rs::service::receiving_end::receiving_end::DeEncapsulationFunction;
use ccsds_epp_rs::service::receiving_end::receiving_end::ReceivingEnd;

const SPACE_DATA_LINK_PROTOCOL_CHANNEL: u16 = 0x2A;
const ENCAPSULATION_PROTOCOL_IDENTIFIER: u8 = 0b010;
const DATA_UNIT: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];

// Encapsulation Protocol ID 2 on space data link protocol channel 0x2A is served.
const SERVICE_ACCESS_POINTS: [ServiceAccessPoint<u16>; 1] = [ServiceAccessPoint {
    space_data_link_protocol_channel: SPACE_DATA_LINK_PROTOCOL_CHANNEL,
    encapsulation_protocol_identifier: ENCAPSULATION_PROTOCOL_IDENTIFIER,
    encapsulation_protocol_identifier_extension: None,
}];

// Encapsulation Packets received from the space data link protocol.
const ENCAPSULATION_PACKET: [u8; 6] = [0xE9, 0x06, 0xDE, 0xAD, 0xBE, 0xEF];
const ENCAPSULATION_IDLE_PACKET: [u8; 1] = [0xE0];

fn run() -> Result<(), &'static str> {
    let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS));

    // The indication borrows from the received octets.
    match receiving_end.receive(&ENCAPSULATION_PACKET, SPACE_DATA_LINK_PROTOCOL_CHANNEL) {
        Ok(Some(encapsulation_indication)) => {
            println!("receiving_end: ENCAPSULATION.indication {:02X?}, channel {:#04X}, Encapsulation Protocol ID {}", encapsulation_indication.data_unit, encapsulation_indication.space_data_link_protocol_channel, encapsulation_indication.encapsulation_protocol_identifier);

            if encapsulation_indication.data_unit != DATA_UNIT || encapsulation_indication.encapsulation_protocol_identifier != ENCAPSULATION_PROTOCOL_IDENTIFIER {
                return Err("unexpected encapsulation indication");
            }
        },
        Ok(None) => return Err("unexpected encapsulation idle packet"),
        Err(_) => return Err("encapsulation packet reception failed"),
    }

    // Encapsulation Idle Packets are discarded.
    match receiving_end.receive(&ENCAPSULATION_IDLE_PACKET, SPACE_DATA_LINK_PROTOCOL_CHANNEL) {
        Ok(None) => println!("receiving_end: Encapsulation Idle Packet discarded"),
        Ok(Some(_)) => return Err("unexpected encapsulation indication"),
        Err(_) => return Err("encapsulation idle packet reception failed"),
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
