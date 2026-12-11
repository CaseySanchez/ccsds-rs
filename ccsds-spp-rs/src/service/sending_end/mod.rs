pub mod sending_end;

use core::convert::Infallible;

use crate::function::packet_assembly_function::PacketAssemblyFunctionError;
use crate::function::packet_transfer_function::PacketTransferFunctionError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendingEndError<SenderError = Infallible> {
    UnmanagedApplicationProcessIdentifier(u16),
    PacketAssemblyFunctionError(PacketAssemblyFunctionError),
    PacketTransferFunctionError(PacketTransferFunctionError),
    SenderError(SenderError),
}
