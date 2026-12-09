pub mod virtual_channel_packet_extraction_function;

use core::convert::Infallible;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualChannelPacketExtractionFunctionError<UserError = Infallible> {
    UserError(UserError),
}
