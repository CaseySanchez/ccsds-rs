use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;

pub use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::FrameErrorControlFieldError;

/// CCSDS 732.1-B-3 - 4.1.6 Frame Error Control Field
pub struct FrameErrorControlField<'a> {
    buffer: &'a [u8],
}

impl<'a> FrameErrorControlField<'a> {
    /// CCSDS 732.1-B-3 - 4.1.6.2 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, FrameErrorControlFieldError> {
        if buffer.len() != FRAME_ERROR_CONTROL_FIELD_LENGTH {
            return Err(FrameErrorControlFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - 4.1.6 Frame Error Control Field
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 4.1.6 Frame Error Control Field
    pub fn frame_error_control_field(&self) -> u16 {
        let mut frame_error_control_field = 0u16;

        frame_error_control_field |= (self.buffer[0] as u16) << 8;
        frame_error_control_field |= self.buffer[1] as u16;

        frame_error_control_field
    }

    /// CCSDS 732.1-B-3 - 4.1.6 Frame Error Control Field
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
    use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlField;
    use crate::protocol_data_unit::uslp_transfer_frame::frame_error_control_field::frame_error_control_field::FrameErrorControlFieldError;

    #[test]
    fn decodes_field() {
        let buffer = [0x29, 0xB1];

        match FrameErrorControlField::new(&buffer) {
            Ok(frame_error_control_field) => assert_eq!(frame_error_control_field.frame_error_control_field(), 0x29B1),
            Err(_) => panic!("invalid frame error control field"),
        }

        assert!(matches!(FrameErrorControlField::new(&[0]), Err(FrameErrorControlFieldError::InvalidLength)));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; FRAME_ERROR_CONTROL_FIELD_LENGTH];

        let octets = match FrameErrorControlField::new(&buffer) {
            Ok(frame_error_control_field) => frame_error_control_field.buffer(),
            Err(frame_error_control_field_error) => panic!("invalid frame error control field: {:?}", frame_error_control_field_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_frame_error_control_field() {
        let buffer = [0xFFu8; FRAME_ERROR_CONTROL_FIELD_LENGTH];

        let octets = match FrameErrorControlField::new(&buffer) {
            Ok(frame_error_control_field) => frame_error_control_field.into_buffer(),
            Err(frame_error_control_field_error) => panic!("invalid frame error control field: {:?}", frame_error_control_field_error),
        };

        assert_eq!(octets, &buffer);
    }
}
