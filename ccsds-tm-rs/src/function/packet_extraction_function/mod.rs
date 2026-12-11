pub mod packet_extraction_function;

use crate::service::PacketQualityIndicator;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketExtractionFunctionError {
    InvalidGlobalVirtualChannelIdentifier,
    InvalidBufferLength,
    InvalidFirstHeaderPointer,
    InvalidPacketVersionNumber,
    InvalidPacketLength,
}

/// CCSDS 132.0-B-3 - 4.3.2.5 Packet Extraction Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketExtractionOutput<'a> {
    pub packet: &'a [u8],
    pub packet_version_number: u8,
    pub packet_quality_indicator: PacketQualityIndicator,
}
