pub mod segment_header;
pub mod segment_header_mut;

/// CCSDS 232.0-B-4 - 4.1.3.2.2.1 General
pub const SEGMENT_HEADER_LENGTH: usize = 1;

/// CCSDS 232.0-B-4 - 4.1.3.2.2.2 Sequence Flags
pub const SEQUENCE_FLAGS_CONTINUING_PORTION: u8 = 0b00;

/// CCSDS 232.0-B-4 - 4.1.3.2.2.2 Sequence Flags
pub const SEQUENCE_FLAGS_FIRST_PORTION: u8 = 0b01;

/// CCSDS 232.0-B-4 - 4.1.3.2.2.2 Sequence Flags
pub const SEQUENCE_FLAGS_LAST_PORTION: u8 = 0b10;

/// CCSDS 232.0-B-4 - 4.1.3.2.2.2 Sequence Flags
pub const SEQUENCE_FLAGS_NO_SEGMENTATION: u8 = 0b11;

/// CCSDS 232.0-B-4 - 4.1.3.2.2.3 Multiplexer Access Point Identifier
pub const MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM: u8 = 0b11_1111;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentHeaderError {
    InvalidLength,
    InvalidMultiplexerAccessPointIdentifier,
}

/// CCSDS 232.0-B-4 - 4.1.3.2.2.2 Sequence Flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceFlags {
    ContinuingPortion,
    FirstPortion,
    LastPortion,
    NoSegmentation,
}

impl TryFrom<u8> for SequenceFlags {
    type Error = u8;

    /// CCSDS 232.0-B-4 - 4.1.3.2.2.2 Sequence Flags
    fn try_from(sequence_flags: u8) -> Result<Self, Self::Error> {
        match sequence_flags {
            SEQUENCE_FLAGS_CONTINUING_PORTION => Ok(SequenceFlags::ContinuingPortion),
            SEQUENCE_FLAGS_FIRST_PORTION => Ok(SequenceFlags::FirstPortion),
            SEQUENCE_FLAGS_LAST_PORTION => Ok(SequenceFlags::LastPortion),
            SEQUENCE_FLAGS_NO_SEGMENTATION => Ok(SequenceFlags::NoSegmentation),
            _ => Err(sequence_flags),
        }
    }
}

impl From<SequenceFlags> for u8 {
    /// CCSDS 232.0-B-4 - 4.1.3.2.2.2 Sequence Flags
    fn from(sequence_flags: SequenceFlags) -> u8 {
        match sequence_flags {
            SequenceFlags::ContinuingPortion => SEQUENCE_FLAGS_CONTINUING_PORTION,
            SequenceFlags::FirstPortion => SEQUENCE_FLAGS_FIRST_PORTION,
            SequenceFlags::LastPortion => SEQUENCE_FLAGS_LAST_PORTION,
            SequenceFlags::NoSegmentation => SEQUENCE_FLAGS_NO_SEGMENTATION,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;

    #[test]
    fn converts_sequence_flags() {
        assert_eq!(SequenceFlags::try_from(0b00), Ok(SequenceFlags::ContinuingPortion));
        assert_eq!(SequenceFlags::try_from(0b01), Ok(SequenceFlags::FirstPortion));
        assert_eq!(SequenceFlags::try_from(0b10), Ok(SequenceFlags::LastPortion));
        assert_eq!(SequenceFlags::try_from(0b11), Ok(SequenceFlags::NoSegmentation));
        assert_eq!(SequenceFlags::try_from(0b100), Err(0b100));
        assert_eq!(u8::from(SequenceFlags::FirstPortion), 0b01);
    }
}
