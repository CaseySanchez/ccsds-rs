use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::SEGMENT_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header::SegmentHeader;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::segment_header::segment_header_mut::SegmentHeaderMut;

pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_data_field::frame_data_unit::FrameDataUnitError;

/// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
pub struct FrameDataUnitMut<'a> {
    buffer: &'a mut [u8],
    presence_of_segment_header: bool,
}

impl<'a> FrameDataUnitMut<'a> {
    /// CCSDS 232.0-B-4 - 4.1.3.2.1 General
    pub fn new(buffer: &'a mut [u8], presence_of_segment_header: bool) -> Result<Self, FrameDataUnitError> {
        if presence_of_segment_header && buffer.len() < SEGMENT_HEADER_LENGTH {
            return Err(FrameDataUnitError::InvalidLength);
        }

        Ok(Self { buffer, presence_of_segment_header })
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn segment_header(&self) -> Option<SegmentHeader<'_>> {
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

    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn segment_header_mut(&mut self) -> Option<SegmentHeaderMut<'_>> {
        if !self.presence_of_segment_header {
            return None;
        }

        let segment_header_start = 0usize;
        let segment_header_end = segment_header_start + SEGMENT_HEADER_LENGTH;

        match SegmentHeaderMut::new(&mut self.buffer[segment_header_start..segment_header_end]) {
            Ok(segment_header) => Some(segment_header),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
    pub fn user_data(&self) -> &[u8] {
        let segment_header_length = if self.presence_of_segment_header { SEGMENT_HEADER_LENGTH } else { 0 };
        let user_data_start = segment_header_length;
        let user_data_end = self.buffer.len();

        &self.buffer[user_data_start..user_data_end]
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
    pub fn user_data_mut(&mut self) -> &mut [u8] {
        let segment_header_length = if self.presence_of_segment_header { SEGMENT_HEADER_LENGTH } else { 0 };
        let user_data_start = segment_header_length;
        let user_data_end = self.buffer.len();

        &mut self.buffer[user_data_start..user_data_end]
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2.2 Segment Header
    pub fn into_segment_header_mut(self) -> Option<SegmentHeaderMut<'a>> {
        if !self.presence_of_segment_header {
            return None;
        }

        let segment_header_start = 0usize;
        let segment_header_end = segment_header_start + SEGMENT_HEADER_LENGTH;

        let buffer = self.buffer;

        match SegmentHeaderMut::new(&mut buffer[segment_header_start..segment_header_end]) {
            Ok(segment_header) => Some(segment_header),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.3.2 Frame Data Unit
    pub fn into_user_data_mut(self) -> &'a mut [u8] {
        let segment_header_length = if self.presence_of_segment_header { SEGMENT_HEADER_LENGTH } else { 0 };
        let user_data_start = segment_header_length;
        let buffer = self.buffer;

        let user_data_end = buffer.len();

        &mut buffer[user_data_start..user_data_end]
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

        let mut frame_data_unit = match FrameDataUnitMut::new(&mut buffer, true) {
            Ok(frame_data_unit) => frame_data_unit,
            Err(_) => panic!("invalid frame data unit"),
        };

        match frame_data_unit.segment_header_mut() {
            Some(mut segment_header) => {
                segment_header.set_sequence_flags(SequenceFlags::FirstPortion);

                assert_eq!(segment_header.set_multiplexer_access_point_identifier(5), Ok(()));
            },
            None => panic!("missing segment header"),
        }

        frame_data_unit.user_data_mut().copy_from_slice(&[0xAB, 0xCD]);

        assert_eq!(buffer, [0b0100_0101, 0xAB, 0xCD]);
    }

    #[test]
    fn rejects_missing_segment_header() {
        assert!(matches!(FrameDataUnitMut::new(&mut [], true), Err(FrameDataUnitError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; 3];

        let mut frame_data_unit = match FrameDataUnitMut::new(&mut buffer, true) {
            Ok(frame_data_unit) => frame_data_unit,
            Err(frame_data_unit_error) => panic!("invalid frame data unit: {:?}", frame_data_unit_error),
        };

        assert_eq!(frame_data_unit.buffer(), &[0u8; 3]);

        frame_data_unit.buffer_mut().fill(0xFF);

        assert_eq!(frame_data_unit.buffer(), &[0xFF; 3]);
        assert_eq!(buffer, [0xFF; 3]);
    }

    #[test]
    fn reads_segment_header_and_user_data() {
        let mut buffer = [0b1100_0011, 0xAB, 0xCD];

        match FrameDataUnitMut::new(&mut buffer, true) {
            Ok(frame_data_unit) => {
                assert_eq!(frame_data_unit.segment_header().map(|segment_header| segment_header.multiplexer_access_point_identifier()), Some(3));
                assert_eq!(frame_data_unit.user_data(), &[0xAB, 0xCD]);
            },
            Err(frame_data_unit_error) => panic!("{frame_data_unit_error:?}"),
        }
    }

    #[test]
    fn omits_absent_segment_header() {
        let mut buffer = [0xAB, 0xCD];

        match FrameDataUnitMut::new(&mut buffer, false) {
            Ok(mut frame_data_unit) => {
                assert!(frame_data_unit.segment_header().is_none());
                assert!(frame_data_unit.segment_header_mut().is_none());
                assert_eq!(frame_data_unit.user_data(), &[0xAB, 0xCD]);
            },
            Err(frame_data_unit_error) => panic!("{frame_data_unit_error:?}"),
        }
    }

    #[test]
    fn into_subfields_outlive_frame_data_unit_mut() {
        let mut buffer = [0u8; 3];

        let segment_header = match FrameDataUnitMut::new(&mut buffer, true) {
            Ok(frame_data_unit) => frame_data_unit.into_segment_header_mut(),
            Err(frame_data_unit_error) => panic!("invalid frame data unit: {:?}", frame_data_unit_error),
        };

        match segment_header {
            Some(mut segment_header) => segment_header.buffer_mut().copy_from_slice(&[0b0100_0101]),
            None => panic!("missing segment header"),
        }

        let user_data = match FrameDataUnitMut::new(&mut buffer, true) {
            Ok(frame_data_unit) => frame_data_unit.into_user_data_mut(),
            Err(frame_data_unit_error) => panic!("invalid frame data unit: {:?}", frame_data_unit_error),
        };

        user_data.copy_from_slice(&[0xAB, 0xCD]);

        assert_eq!(buffer, [0b0100_0101, 0xAB, 0xCD]);

        let mut buffer = [0u8; 2];

        let segment_header = match FrameDataUnitMut::new(&mut buffer, false) {
            Ok(frame_data_unit) => frame_data_unit.into_segment_header_mut(),
            Err(frame_data_unit_error) => panic!("invalid frame data unit: {:?}", frame_data_unit_error),
        };

        assert!(segment_header.is_none());
    }
}
