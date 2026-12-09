pub mod packet_sequence_control;
pub mod packet_sequence_control_mut;

pub const PACKET_SEQUENCE_CONTROL_LENGTH: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketSequenceControlError {
    InvalidLength,
    InvalidPacketSequenceCountOrPacketName,
}

/// CCSDS 133.0-B-2 - 4.1.3.4.3 Packet Sequence Count or Packet Name
pub const PACKET_SEQUENCE_COUNT_OR_PACKET_NAME_MAXIMUM: u16 = 0b11_1111_1111_1111;

pub const SEQUENCE_FLAGS_CONTINUATION: u8 = 0b00;
pub const SEQUENCE_FLAGS_FIRST: u8 = 0b01;
pub const SEQUENCE_FLAGS_LAST: u8 = 0b10;
pub const SEQUENCE_FLAGS_UNSEGMENTED: u8 = 0b11;

/// CCSDS 133.0-B-2 - 4.1.3.4.2 Sequence Flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceFlags {
    Continuation,
    First,
    Last,
    Unsegmented,
}

impl TryFrom<u8> for SequenceFlags {
    type Error = u8;

    /// CCSDS 133.0-B-2 - 4.1.3.4.2.2 Sequence Flags
    fn try_from(sequence_flags: u8) -> Result<Self, Self::Error> {
        match sequence_flags {
            SEQUENCE_FLAGS_CONTINUATION => Ok(SequenceFlags::Continuation),
            SEQUENCE_FLAGS_FIRST => Ok(SequenceFlags::First),
            SEQUENCE_FLAGS_LAST => Ok(SequenceFlags::Last),
            SEQUENCE_FLAGS_UNSEGMENTED => Ok(SequenceFlags::Unsegmented),
            _ => Err(sequence_flags)
        }
    }
}

impl From<SequenceFlags> for u8 {
    /// CCSDS 133.0-B-2 - 4.1.3.4.2.2 Sequence Flags
    fn from(sequence_flags: SequenceFlags) -> u8 {
        match sequence_flags {
            SequenceFlags::Continuation => SEQUENCE_FLAGS_CONTINUATION,
            SequenceFlags::First => SEQUENCE_FLAGS_FIRST,
            SequenceFlags::Last => SEQUENCE_FLAGS_LAST,
            SequenceFlags::Unsegmented => SEQUENCE_FLAGS_UNSEGMENTED,
        }
    }
}
