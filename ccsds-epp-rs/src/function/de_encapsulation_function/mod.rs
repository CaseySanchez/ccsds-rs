pub mod de_encapsulation_function;

use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeEncapsulationFunctionError {
    UnmanagedServiceAccessPoint,
    EncapsulationPacketError(EncapsulationPacketError),
}
