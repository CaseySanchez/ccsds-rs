pub mod encapsulation_function;

use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;
use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncapsulationFunctionError {
    InvalidMinimumDataUnitLength,
    InvalidMaximumDataUnitLength,
    InvalidValidEncapsulationProtocolIdentifiers,
    InvalidValidExtendedEncapsulationProtocolIdentifiers,
    InvalidDataUnitLength,
    InvalidEncapsulationProtocolIdentifier,
    InvalidEncapsulationProtocolIdentifierExtension,
    PacketLengthExceedsMaximum,
    BufferTooSmall,
    PacketHeaderError(PacketHeaderError),
    EncapsulationPacketError(EncapsulationPacketError),
}
