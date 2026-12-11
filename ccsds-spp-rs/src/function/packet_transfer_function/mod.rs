pub mod packet_transfer_function;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketTransferFunctionError {
    InvalidMaximumPacketLength,
    PacketLengthExceedsMaximum,
}
