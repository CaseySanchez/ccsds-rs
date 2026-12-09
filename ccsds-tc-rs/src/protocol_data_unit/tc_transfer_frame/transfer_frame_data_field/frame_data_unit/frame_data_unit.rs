use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header::SegmentHeader;

pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::FrameDataUnitError;

/// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
pub struct FrameDataUnit<'a> {
    pub segment_header: Option<SegmentHeader<'a>>,
    pub user_data: &'a [u8],
}

impl<'a> FrameDataUnit<'a> {
    /// CCSDS 232.0-B-4 - 4.1.3.2.1 General
    pub fn new(buffer: &'a [u8], presence_of_segment_header: bool) -> Result<Self, FrameDataUnitError> {
        if !presence_of_segment_header {
            return Ok(Self { segment_header: None, user_data: buffer });
        }

        let (segment_header, user_data) = match buffer.split_at_checked(SEGMENT_HEADER_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(FrameDataUnitError::InvalidLength),
        };

        let segment_header = match SegmentHeader::new(segment_header) {
            Ok(segment_header) => segment_header,
            Err(segment_header_error) => return Err(FrameDataUnitError::SegmentHeaderError(segment_header_error)),
        };

        Ok(Self { segment_header: Some(segment_header), user_data })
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

        match frame_data_unit.segment_header {
            Some(segment_header) => {
                assert_eq!(segment_header.sequence_flags(), SequenceFlags::NoSegmentation);
                assert_eq!(segment_header.multiplexer_access_point_identifier(), 3);
            },
            None => panic!("missing segment header"),
        }

        assert_eq!(frame_data_unit.user_data, &[0xAB, 0xCD]);
    }

    #[test]
    fn views_user_data_without_segment_header() {
        let buffer = [0xAB, 0xCD];

        let frame_data_unit = match FrameDataUnit::new(&buffer, false) {
            Ok(frame_data_unit) => frame_data_unit,
            Err(_) => panic!("invalid frame data unit"),
        };

        assert!(frame_data_unit.segment_header.is_none());
        assert_eq!(frame_data_unit.user_data, &[0xAB, 0xCD]);
    }

    #[test]
    fn rejects_missing_segment_header() {
        assert!(matches!(FrameDataUnit::new(&[], true), Err(FrameDataUnitError::InvalidLength)));
    }
}
