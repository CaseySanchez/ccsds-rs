pub mod virtual_channel_packet_processing_function;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelPacketProcessingFunctionError {
    InvalidDataFieldContent,
    UnmanagedServiceAccessPoint,
    InvalidPacketVersionNumber,
    InvalidPacketLength,
}
