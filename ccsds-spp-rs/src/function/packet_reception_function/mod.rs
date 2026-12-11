pub mod packet_reception_function;

use crate::protocol_data_unit::space_packet::SpacePacketError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketReceptionFunctionError {
    UnmanagedApplicationProcessIdentifier(u16),
    SpacePacketError(SpacePacketError),
}
