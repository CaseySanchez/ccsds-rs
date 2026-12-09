use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header_mut::SegmentHeaderMut;

pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::FrameDataUnitError;

/// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
pub struct FrameDataUnitMut<'a> {
    pub segment_header: Option<SegmentHeaderMut<'a>>,
    pub user_data: &'a mut [u8],
}

impl<'a> FrameDataUnitMut<'a> {
    /// CCSDS 232.0-B-4 - 4.1.3.2.1 General
    pub fn new(buffer: &'a mut [u8], presence_of_segment_header: bool) -> Result<Self, FrameDataUnitError> {
        if !presence_of_segment_header {
            return Ok(Self { segment_header: None, user_data: buffer });
        }

        let (segment_header, user_data) = match buffer.split_at_mut_checked(SEGMENT_HEADER_LENGTH) {
            Some(buffers) => buffers,
            None => return Err(FrameDataUnitError::InvalidLength),
        };

        let segment_header = match SegmentHeaderMut::new(segment_header) {
            Ok(segment_header) => segment_header,
            Err(segment_header_error) => return Err(FrameDataUnitError::SegmentHeaderError(segment_header_error)),
        };

        Ok(Self { segment_header: Some(segment_header), user_data })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::frame_data_unit_mut::FrameDataUnitError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::frame_data_unit_mut::FrameDataUnitMut;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SequenceFlags;

    #[test]
    fn writes_segment_header_and_user_data() {
        let mut buffer = [0u8; 3];

        let frame_data_unit = match FrameDataUnitMut::new(&mut buffer, true) {
            Ok(frame_data_unit) => frame_data_unit,
            Err(_) => panic!("invalid frame data unit"),
        };

        match frame_data_unit.segment_header {
            Some(mut segment_header) => {
                segment_header.set_sequence_flags(SequenceFlags::FirstPortion);

                assert_eq!(segment_header.set_multiplexer_access_point_identifier(5), Ok(()));
            },
            None => panic!("missing segment header"),
        }

        frame_data_unit.user_data.copy_from_slice(&[0xAB, 0xCD]);

        assert_eq!(buffer, [0b0100_0101, 0xAB, 0xCD]);
    }

    #[test]
    fn rejects_missing_segment_header() {
        assert!(matches!(FrameDataUnitMut::new(&mut [], true), Err(FrameDataUnitError::InvalidLength)));
    }
}
