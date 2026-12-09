use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlField;

pub use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::FrameErrorControlFieldError;

/// CCSDS 232.0-B-4 - 4.1.4 Frame Error Control Field
pub struct FrameErrorControlFieldMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> FrameErrorControlFieldMut<'a> {
    /// CCSDS 232.0-B-4 - 4.1.4.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, FrameErrorControlFieldError> {
        if buffer.len() != FRAME_ERROR_CONTROL_FIELD_LENGTH {
            return Err(FrameErrorControlFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 232.0-B-4 - 4.1.4 Frame Error Control Field
    pub fn frame_error_control_field(&self) -> FrameErrorControlField<'_> {
        FrameErrorControlField { buffer: self.buffer }
    }

    /// CCSDS 232.0-B-4 - 4.1.4 Frame Error Control Field
    pub fn set_frame_error_control_field(&mut self, frame_error_control_field: u16) {
        self.buffer[0] = (frame_error_control_field >> 8) as u8;
        self.buffer[1] = frame_error_control_field as u8;
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;

    #[test]
    fn encodes_field() {
        let mut buffer = [0u8; 2];

        let mut frame_error_control_field = match FrameErrorControlFieldMut::new(&mut buffer) {
            Ok(frame_error_control_field) => frame_error_control_field,
            Err(_) => panic!("invalid frame error control field"),
        };

        frame_error_control_field.set_frame_error_control_field(0x29B1);

        assert_eq!(frame_error_control_field.frame_error_control_field().frame_error_control_field(), 0x29B1);
        assert_eq!(buffer, [0x29, 0xB1]);
    }
}
