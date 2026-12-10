pub mod packet_header;
pub mod encapsulated_data_field;

pub mod encapsulation_packet;
pub mod encapsulation_packet_mut;

pub use crate::protocol_data_unit::encapsulation_packet::encapsulated_data_field::EncapsulatedDataFieldError;
pub use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;


/// CCSDS 133.1-B-3 - 4.1.1 General
pub const ENCAPSULATION_PACKET_MINIMUM_LENGTH: u64 = 1;

/// CCSDS 133.1-B-3 - 4.1.1 General
pub const ENCAPSULATION_PACKET_MAXIMUM_LENGTH: u64 = 4_294_967_295;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncapsulationPacketError {
    InvalidLength,
    PacketLengthMismatch,
    AbsentEncapsulatedDataFieldNotIdle,
    PacketHeaderError(PacketHeaderError),
    EncapsulatedDataFieldError(EncapsulatedDataFieldError),
}
