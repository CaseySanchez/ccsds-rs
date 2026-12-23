use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;

pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SegmentHeaderError;
pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;

/// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
pub struct SegmentHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> SegmentHeader<'a> {
    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn new(buffer: &'a [u8]) -> Result<Self, SegmentHeaderError> {
        if buffer.len() != SEGMENT_HEADER_LENGTH {
            return Err(SegmentHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2.2 Sequence Flags
    pub fn sequence_flags(&self) -> SequenceFlags {
        let mut sequence_flags = 0u8;

        sequence_flags |= (self.buffer[0] & 0b1100_0000) >> 6;

        match SequenceFlags::try_from(sequence_flags) {
            Ok(sequence_flags) => sequence_flags,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2.3 Multiplexer Access Point Identifier
    pub fn multiplexer_access_point_identifier(&self) -> u8 {
        let mut multiplexer_access_point_identifier = 0u8;

        multiplexer_access_point_identifier |= self.buffer[0] & 0b0011_1111;

        multiplexer_access_point_identifier
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header::SegmentHeader;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header::SegmentHeaderError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header::SequenceFlags;

    #[test]
    fn decodes_fields() {
        let buffer = [0b0110_1010];

        let segment_header = match SegmentHeader::new(&buffer) {
            Ok(segment_header) => segment_header,
            Err(_) => panic!("invalid segment header"),
        };

        assert_eq!(segment_header.sequence_flags(), SequenceFlags::FirstPortion);
        assert_eq!(segment_header.multiplexer_access_point_identifier(), 0b10_1010);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(SegmentHeader::new(&[]), Err(SegmentHeaderError::InvalidLength)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; SEGMENT_HEADER_LENGTH];

        let octets = match SegmentHeader::new(&buffer) {
            Ok(segment_header) => segment_header.buffer(),
            Err(segment_header_error) => panic!("invalid segment header: {:?}", segment_header_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_segment_header() {
        let buffer = [0b0110_1010];

        let octets = match SegmentHeader::new(&buffer) {
            Ok(segment_header) => segment_header.into_buffer(),
            Err(segment_header_error) => panic!("invalid segment header: {:?}", segment_header_error),
        };

        assert_eq!(octets, &buffer);
    }
}
