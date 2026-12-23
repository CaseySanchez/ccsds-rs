use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::GENERATING_POLYNOMIAL;
use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::PRESETTING_POLYNOMIAL;

pub use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::FrameErrorControlFieldError;

/// CCSDS 732.0-B-5 - 4.1.6 Frame Error Control Field
pub struct FrameErrorControlFieldMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> FrameErrorControlFieldMut<'a> {
    /// CCSDS 732.0-B-5 - 4.1.6.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, FrameErrorControlFieldError> {
        if buffer.len() != FRAME_ERROR_CONTROL_FIELD_LENGTH {
            return Err(FrameErrorControlFieldError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.6 Frame Error Control Field
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.6 Frame Error Control Field
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.6 Frame Error Control Field
    pub fn frame_error_control_field(&self) -> u16 {
        let mut frame_error_control_field = 0u16;

        frame_error_control_field |= (self.buffer[0] as u16) << 8;
        frame_error_control_field |= self.buffer[1] as u16;

        frame_error_control_field
    }

    /// CCSDS 732.0-B-5 - 4.1.6 Frame Error Control Field
    pub fn set_frame_error_control_field(&mut self, frame_error_control_field: u16) {
        self.buffer[0] = (frame_error_control_field >> 8) as u8;
        self.buffer[1] = frame_error_control_field as u8;
    }

    /// CCSDS 732.0-B-5 - 4.1.6.2 Frame Error Control Field Encoding Procedure
    pub fn frame_error_control_field_encoding_procedure(&mut self, transfer_frame: &[u8]) {
        self.set_frame_error_control_field(Self::cyclic_redundancy_check(transfer_frame));
    }

    /// CCSDS 732.0-B-5 - 4.1.6.2 Frame Error Control Field Encoding Procedure
    fn cyclic_redundancy_check(buffer: &[u8]) -> u16 {
        let mut shift_register = PRESETTING_POLYNOMIAL;

        for octet in buffer {
            shift_register ^= (*octet as u16) << 8;

            for _ in 0..8 {
                if shift_register & 0x8000 != 0 {
                    shift_register = (shift_register << 1) ^ GENERATING_POLYNOMIAL;
                } else {
                    shift_register <<= 1;
                }
            }
        }

        shift_register
    }

    /// CCSDS 732.0-B-5 - 4.1.6 Frame Error Control Field
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::FRAME_ERROR_CONTROL_FIELD_LENGTH;
    use crate::protocol_data_unit::aos_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;

    #[test]
    fn encodes_field() {
        let mut buffer = [0u8; 2];

        let mut frame_error_control_field = match FrameErrorControlFieldMut::new(&mut buffer) {
            Ok(frame_error_control_field) => frame_error_control_field,
            Err(_) => panic!("invalid frame error control field"),
        };

        frame_error_control_field.set_frame_error_control_field(0x29B1);

        assert_eq!(frame_error_control_field.frame_error_control_field(), 0x29B1);
        assert_eq!(buffer, [0x29, 0xB1]);
    }

    #[test]
    fn encodes_check_value() {
        let mut buffer = [0u8; 2];

        let mut frame_error_control_field = match FrameErrorControlFieldMut::new(&mut buffer) {
            Ok(frame_error_control_field) => frame_error_control_field,
            Err(_) => panic!("invalid frame error control field"),
        };

        frame_error_control_field.frame_error_control_field_encoding_procedure(b"123456789");

        assert_eq!(frame_error_control_field.frame_error_control_field(), 0x29B1);

        frame_error_control_field.frame_error_control_field_encoding_procedure(&[]);

        assert_eq!(frame_error_control_field.frame_error_control_field(), 0xFFFF);
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; FRAME_ERROR_CONTROL_FIELD_LENGTH];

        let mut frame_error_control_field = match FrameErrorControlFieldMut::new(&mut buffer) {
            Ok(frame_error_control_field) => frame_error_control_field,
            Err(frame_error_control_field_error) => panic!("invalid frame error control field: {:?}", frame_error_control_field_error),
        };

        assert_eq!(frame_error_control_field.buffer(), &[0u8; FRAME_ERROR_CONTROL_FIELD_LENGTH]);

        frame_error_control_field.buffer_mut().fill(0xFF);

        assert_eq!(frame_error_control_field.buffer(), &[0xFF; FRAME_ERROR_CONTROL_FIELD_LENGTH]);
        assert_eq!(buffer, [0xFF; FRAME_ERROR_CONTROL_FIELD_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_frame_error_control_field_mut() {
        let mut buffer = [0u8; FRAME_ERROR_CONTROL_FIELD_LENGTH];

        let octets = match FrameErrorControlFieldMut::new(&mut buffer) {
            Ok(frame_error_control_field) => frame_error_control_field.into_buffer_mut(),
            Err(frame_error_control_field_error) => panic!("invalid frame error control field: {:?}", frame_error_control_field_error),
        };

        octets.copy_from_slice(&[0xFF; FRAME_ERROR_CONTROL_FIELD_LENGTH]);

        assert_eq!(buffer, [0xFF; FRAME_ERROR_CONTROL_FIELD_LENGTH]);
    }
}
