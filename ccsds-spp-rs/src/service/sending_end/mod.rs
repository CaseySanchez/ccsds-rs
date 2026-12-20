pub mod sending_end;
#[cfg(feature = "async")]
pub mod async_sending_end;

#[cfg(feature = "async")]
use core::convert::Infallible;

use crate::function::packet_assembly_function::PacketAssemblyFunctionError;
use crate::function::packet_transfer_function::PacketTransferFunctionError;
use crate::protocol_data_unit::space_packet::SpacePacketError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendingEndError {
    UnmanagedApplicationProcessIdentifier(u16),
    PacketAssemblyFunctionError(PacketAssemblyFunctionError),
    PacketTransferFunctionError(PacketTransferFunctionError),
    SpacePacketError(SpacePacketError),
}

#[cfg(feature = "async")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncSendingEndError<DeliverError = Infallible> {
    SendingEndError(SendingEndError),
    DeliverError(DeliverError),
}
