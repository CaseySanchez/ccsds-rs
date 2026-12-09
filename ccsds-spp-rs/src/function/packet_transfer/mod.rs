pub mod packet_transfer;

use core::convert::Infallible;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketTransferError<SenderError = Infallible> {
    InvalidMaximumPacketLength,
    PacketLengthExceedsMaximum,
    SenderError(SenderError),
}
