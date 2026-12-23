use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;

pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SegmentHeaderError;
pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;

/// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
pub struct SegmentHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> SegmentHeaderMut<'a> {
    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, SegmentHeaderError> {
        if buffer.len() != SEGMENT_HEADER_LENGTH {
            return Err(SegmentHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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

    /// CCSDS 232.0-B-4 - 4.1.3.2.2.2 Sequence Flags
    pub fn set_sequence_flags(&mut self, sequence_flags: SequenceFlags) {
        let sequence_flags = u8::from(sequence_flags);

        self.buffer[0] &= !0b1100_0000;
        self.buffer[0] |= (sequence_flags << 6) & 0b1100_0000;
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2.3 Multiplexer Access Point Identifier
    pub fn set_multiplexer_access_point_identifier(&mut self, multiplexer_access_point_identifier: u8) -> Result<(), SegmentHeaderError> {
        if multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(SegmentHeaderError::InvalidMultiplexerAccessPointIdentifier);
        }

        self.buffer[0] &= !0b0011_1111;
        self.buffer[0] |= multiplexer_access_point_identifier & 0b0011_1111;

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header_mut::SegmentHeaderError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header_mut::SegmentHeaderMut;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header_mut::SequenceFlags;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8];

        let mut segment_header = match SegmentHeaderMut::new(&mut buffer) {
            Ok(segment_header) => segment_header,
            Err(_) => panic!("invalid segment header"),
        };

        segment_header.set_sequence_flags(SequenceFlags::LastPortion);

        assert_eq!(segment_header.set_multiplexer_access_point_identifier(0b10_1010), Ok(()));
        assert_eq!(segment_header.set_multiplexer_access_point_identifier(64), Err(SegmentHeaderError::InvalidMultiplexerAccessPointIdentifier));
        assert_eq!(segment_header.sequence_flags(), SequenceFlags::LastPortion);
        assert_eq!(segment_header.multiplexer_access_point_identifier(), 0b10_1010);
        assert_eq!(buffer, [0b1010_1010]);
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; SEGMENT_HEADER_LENGTH];

        let mut segment_header = match SegmentHeaderMut::new(&mut buffer) {
            Ok(segment_header) => segment_header,
            Err(segment_header_error) => panic!("invalid segment header: {:?}", segment_header_error),
        };

        assert_eq!(segment_header.buffer(), &[0u8; SEGMENT_HEADER_LENGTH]);

        segment_header.buffer_mut().fill(0xFF);

        assert_eq!(segment_header.buffer(), &[0xFF; SEGMENT_HEADER_LENGTH]);
        assert_eq!(buffer, [0xFF; SEGMENT_HEADER_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_segment_header_mut() {
        let mut buffer = [0u8; SEGMENT_HEADER_LENGTH];

        let octets = match SegmentHeaderMut::new(&mut buffer) {
            Ok(segment_header) => segment_header.into_buffer_mut(),
            Err(segment_header_error) => panic!("invalid segment header: {:?}", segment_header_error),
        };

        octets.copy_from_slice(&[0b1010_1010]);

        assert_eq!(buffer, [0b1010_1010]);
    }
}
