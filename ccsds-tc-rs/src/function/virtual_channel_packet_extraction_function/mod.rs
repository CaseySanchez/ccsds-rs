pub mod virtual_channel_packet_extraction_function;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelPacketExtractionFunctionError {
    InvalidDataFieldContent,
    UnmanagedServiceAccessPoint,
}
