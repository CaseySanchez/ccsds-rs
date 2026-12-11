pub mod packet_extraction_function;

use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::multiplexing_protocol_data_unit::MultiplexingProtocolDataUnitError;
use crate::service::PacketQualityIndicator;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketExtractionFunctionError {
    InvalidBufferLength,
    InvalidFirstHeaderPointer,
    InvalidPacketVersionNumber,
    InvalidPacketLength,
    MultiplexingProtocolDataUnitError(MultiplexingProtocolDataUnitError),
}

/// CCSDS 732.0-B-5 - 4.3.2.5 Packet Extraction Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketExtractionOutput<'a> {
    pub packet: &'a [u8],
    pub packet_version_number: u8,
    pub packet_quality_indicator: PacketQualityIndicator,
}
