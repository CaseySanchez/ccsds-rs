pub mod encapsulation_function;
pub mod de_encapsulation_function;

/// CCSDS 133.1-B-3 - 2.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceAccessPoint<SpaceDataLinkProtocolChannel> {
    pub space_data_link_protocol_channel: SpaceDataLinkProtocolChannel,
    pub encapsulation_protocol_identifier: u8,
    pub encapsulation_protocol_identifier_extension: Option<u8>,
}
