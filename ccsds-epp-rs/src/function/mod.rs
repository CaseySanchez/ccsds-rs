pub mod encapsulation_function;
pub mod de_encapsulation_function;

use crate::protocol_data_unit::encapsulation_packet::encapsulation_packet::EncapsulationPacket;

/// CCSDS 133.1-B-3 - 2.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceAccessPoint<SpaceDataLinkProtocolChannel> {
    pub space_data_link_protocol_channel: SpaceDataLinkProtocolChannel,
    pub encapsulation_protocol_identifier: u8,
    pub encapsulation_protocol_identifier_extension: Option<u8>,
}

/// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
pub struct PacketServiceRequest<'p, SpaceDataLinkProtocolChannel> {
    pub encapsulation_packet: EncapsulationPacket<'p>,
    pub space_data_link_protocol_channel: &'p SpaceDataLinkProtocolChannel,
}
