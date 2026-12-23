use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FRAME_HEADER_ERROR_CONTROL_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FrameHeaderErrorControlError;

/// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
pub struct FrameHeaderErrorControlMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> FrameHeaderErrorControlMut<'a> {
    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, FrameHeaderErrorControlError> {
        if buffer.len() != FRAME_HEADER_ERROR_CONTROL_LENGTH {
            return Err(FrameHeaderErrorControlError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn frame_header_error_control(&self) -> u16 {
        let mut frame_header_error_control = 0u16;

        frame_header_error_control |= (self.buffer[0] as u16) << 8;
        frame_header_error_control |= self.buffer[1] as u16;

        frame_header_error_control
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn set_frame_header_error_control(&mut self, frame_header_error_control: u16) {
        self.buffer[0] = (frame_header_error_control >> 8) as u8;
        self.buffer[1] = frame_header_error_control as u8;
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FRAME_HEADER_ERROR_CONTROL_LENGTH;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FrameHeaderErrorControlError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::frame_header_error_control_mut::FrameHeaderErrorControlMut;

    #[test]
    fn encodes_field() {
        let mut buffer = [0u8; 2];

        let mut frame_header_error_control = match FrameHeaderErrorControlMut::new(&mut buffer) {
            Ok(frame_header_error_control) => frame_header_error_control,
            Err(_) => panic!("invalid frame header error control"),
        };

        frame_header_error_control.set_frame_header_error_control(0xABCD);

        assert_eq!(frame_header_error_control.frame_header_error_control(), 0xABCD);
        assert_eq!(buffer, [0xAB, 0xCD]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(FrameHeaderErrorControlMut::new(&mut [0u8; 1]), Err(FrameHeaderErrorControlError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; FRAME_HEADER_ERROR_CONTROL_LENGTH];

        let mut frame_header_error_control = match FrameHeaderErrorControlMut::new(&mut buffer) {
            Ok(frame_header_error_control) => frame_header_error_control,
            Err(frame_header_error_control_error) => panic!("invalid frame header error control: {:?}", frame_header_error_control_error),
        };

        assert_eq!(frame_header_error_control.buffer(), &[0u8; FRAME_HEADER_ERROR_CONTROL_LENGTH]);

        frame_header_error_control.buffer_mut().fill(0xFF);

        assert_eq!(frame_header_error_control.buffer(), &[0xFF; FRAME_HEADER_ERROR_CONTROL_LENGTH]);
        assert_eq!(buffer, [0xFF; FRAME_HEADER_ERROR_CONTROL_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_frame_header_error_control_mut() {
        let mut buffer = [0u8; FRAME_HEADER_ERROR_CONTROL_LENGTH];

        let octets = match FrameHeaderErrorControlMut::new(&mut buffer) {
            Ok(frame_header_error_control) => frame_header_error_control.into_buffer_mut(),
            Err(frame_header_error_control_error) => panic!("invalid frame header error control: {:?}", frame_header_error_control_error),
        };

        octets.copy_from_slice(&[0xFF; FRAME_HEADER_ERROR_CONTROL_LENGTH]);

        assert_eq!(buffer, [0xFF; FRAME_HEADER_ERROR_CONTROL_LENGTH]);
    }
}
