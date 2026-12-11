use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FRAME_HEADER_ERROR_CONTROL_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FrameHeaderErrorControlError;

/// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
pub struct FrameHeaderErrorControl<'a> {
    pub buffer: &'a [u8],
}

impl<'a> FrameHeaderErrorControl<'a> {
    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn new(buffer: &'a [u8]) -> Result<Self, FrameHeaderErrorControlError> {
        if buffer.len() != FRAME_HEADER_ERROR_CONTROL_LENGTH {
            return Err(FrameHeaderErrorControlError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn frame_header_error_control(&self) -> u16 {
        let mut frame_header_error_control = 0u16;

        frame_header_error_control |= (self.buffer[0] as u16) << 8;
        frame_header_error_control |= self.buffer[1] as u16;

        frame_header_error_control
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FrameHeaderErrorControlError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::frame_header_error_control::FrameHeaderErrorControl;

    #[test]
    fn decodes_field() {
        match FrameHeaderErrorControl::new(&[0x12, 0x34]) {
            Ok(frame_header_error_control) => assert_eq!(frame_header_error_control.frame_header_error_control(), 0x1234),
            Err(_) => panic!("invalid frame header error control"),
        }
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(FrameHeaderErrorControl::new(&[0u8; 1]), Err(FrameHeaderErrorControlError::InvalidLength)));
        assert!(matches!(FrameHeaderErrorControl::new(&[0u8; 3]), Err(FrameHeaderErrorControlError::InvalidLength)));
    }
}
