use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header::SegmentHeader;

pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::FrameDataUnitError;

/// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
pub struct FrameDataUnit<'a> {
    buffer: &'a [u8],
    presence_of_segment_header: bool,
}

impl<'a> FrameDataUnit<'a> {
    /// CCSDS 232.0-B-4 - 4.1.3.2.1 General
    pub fn new(buffer: &'a [u8], presence_of_segment_header: bool) -> Result<Self, FrameDataUnitError> {
        if presence_of_segment_header && buffer.len() < SEGMENT_HEADER_LENGTH {
            return Err(FrameDataUnitError::InvalidLength);
        }

        Ok(Self { buffer, presence_of_segment_header })
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn segment_header(&self) -> Option<SegmentHeader<'a>> {
        if !self.presence_of_segment_header {
            return None;
        }

        let segment_header_start = 0usize;
        let segment_header_end = segment_header_start + SEGMENT_HEADER_LENGTH;

        match SegmentHeader::new(&self.buffer[segment_header_start..segment_header_end]) {
            Ok(segment_header) => Some(segment_header),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
    pub fn user_data(&self) -> &'a [u8] {
        let segment_header_length = if self.presence_of_segment_header { SEGMENT_HEADER_LENGTH } else { 0 };
        let user_data_start = segment_header_length;
        let user_data_end = self.buffer.len();

        &self.buffer[user_data_start..user_data_end]
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn into_segment_header(self) -> Option<SegmentHeader<'a>> {
        if !self.presence_of_segment_header {
            return None;
        }

        let segment_header_start = 0usize;
        let segment_header_end = segment_header_start + SEGMENT_HEADER_LENGTH;

        match SegmentHeader::new(&self.buffer[segment_header_start..segment_header_end]) {
            Ok(segment_header) => Some(segment_header),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
    pub fn into_user_data(self) -> &'a [u8] {
        let segment_header_length = if self.presence_of_segment_header { SEGMENT_HEADER_LENGTH } else { 0 };
        let user_data_start = segment_header_length;
        let user_data_end = self.buffer.len();

        &self.buffer[user_data_start..user_data_end]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::frame_data_unit::FrameDataUnit;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::frame_data_unit::FrameDataUnitError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;

    #[test]
    fn splits_segment_header_from_user_data() {
        let buffer = [0b1100_0011, 0xAB, 0xCD];

        let frame_data_unit = match FrameDataUnit::new(&buffer, true) {
            Ok(frame_data_unit) => frame_data_unit,
            Err(_) => panic!("invalid frame data unit"),
        };

        match frame_data_unit.segment_header() {
            Some(segment_header) => {
                assert_eq!(segment_header.sequence_flags(), SequenceFlags::NoSegmentation);
                assert_eq!(segment_header.multiplexer_access_point_identifier(), 3);
            },
            None => panic!("missing segment header"),
        }

        assert_eq!(frame_data_unit.user_data(), &[0xAB, 0xCD]);
    }

    #[test]
    fn views_user_data_without_segment_header() {
        let buffer = [0xAB, 0xCD];

        let frame_data_unit = match FrameDataUnit::new(&buffer, false) {
            Ok(frame_data_unit) => frame_data_unit,
            Err(_) => panic!("invalid frame data unit"),
        };

        assert!(frame_data_unit.segment_header().is_none());
        assert_eq!(frame_data_unit.user_data(), &[0xAB, 0xCD]);
    }

    #[test]
    fn rejects_missing_segment_header() {
        assert!(matches!(FrameDataUnit::new(&[], true), Err(FrameDataUnitError::InvalidLength)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; 3];

        let octets = match FrameDataUnit::new(&buffer, true) {
            Ok(frame_data_unit) => frame_data_unit.buffer(),
            Err(frame_data_unit_error) => panic!("invalid frame data unit: {:?}", frame_data_unit_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_subfields_outlive_frame_data_unit() {
        let buffer = [0b1100_0011, 0xAB, 0xCD];

        let segment_header = match FrameDataUnit::new(&buffer, true) {
            Ok(frame_data_unit) => frame_data_unit.into_segment_header(),
            Err(frame_data_unit_error) => panic!("invalid frame data unit: {:?}", frame_data_unit_error),
        };

        match segment_header {
            Some(segment_header) => assert_eq!(segment_header.buffer(), &[0b1100_0011]),
            None => panic!("missing segment header"),
        }

        let user_data = match FrameDataUnit::new(&buffer, true) {
            Ok(frame_data_unit) => frame_data_unit.into_user_data(),
            Err(frame_data_unit_error) => panic!("invalid frame data unit: {:?}", frame_data_unit_error),
        };

        assert_eq!(user_data, &[0xAB, 0xCD]);

        let buffer = [0xAB, 0xCD];

        let segment_header = match FrameDataUnit::new(&buffer, false) {
            Ok(frame_data_unit) => frame_data_unit.into_segment_header(),
            Err(frame_data_unit_error) => panic!("invalid frame data unit: {:?}", frame_data_unit_error),
        };

        assert!(segment_header.is_none());
    }
}
