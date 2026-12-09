pub mod frame_error_control_field;
pub mod frame_error_control_field_mut;

/// CCSDS 232.0-B-4 - 4.1.4.1 General
pub const FRAME_ERROR_CONTROL_FIELD_LENGTH: usize = 2;

/// CCSDS 232.0-B-4 - 4.1.4.2 Frame Error Control Field Encoding Procedure
pub const GENERATING_POLYNOMIAL: u16 = 0x1021;

/// CCSDS 232.0-B-4 - 4.1.4.2 Frame Error Control Field Encoding Procedure
pub const PRESETTING_POLYNOMIAL: u16 = 0xFFFF;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameErrorControlFieldError {
    InvalidLength,
}

/// CCSDS 232.0-B-4 - 4.1.4.2 Frame Error Control Field Encoding Procedure
pub fn frame_error_control_field_encoding_procedure(transfer_frame: &[u8]) -> u16 {
    cyclic_redundancy_check(transfer_frame)
}

/// CCSDS 232.0-B-4 - 4.1.4.3 Frame Error Control Field Decoding Procedure
pub fn frame_error_control_field_decoding_procedure(transfer_frame: &[u8]) -> u16 {
    cyclic_redundancy_check(transfer_frame)
}

/// CCSDS 232.0-B-4 - 4.1.4.2 Frame Error Control Field Encoding Procedure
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

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_decoding_procedure;
    use crate::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_encoding_procedure;

    #[test]
    fn encodes_check_value() {
        assert_eq!(frame_error_control_field_encoding_procedure(b"123456789"), 0x29B1);
        assert_eq!(frame_error_control_field_encoding_procedure(&[]), 0xFFFF);
    }

    #[test]
    fn decodes_zero_syndrome_for_error_free_codeblock() {
        let mut codeblock = [0x20, 0x01, 0x00, 0x06, 0x00, 0xAB, 0, 0];
        let transfer_frame_start = 0usize;
        let transfer_frame_end = 6usize;
        let frame_error_control_field = frame_error_control_field_encoding_procedure(&codeblock[transfer_frame_start..transfer_frame_end]);

        codeblock[6] = (frame_error_control_field >> 8) as u8;
        codeblock[7] = frame_error_control_field as u8;

        assert_eq!(frame_error_control_field_decoding_procedure(&codeblock), 0);

        codeblock[5] ^= 0x01;

        assert_ne!(frame_error_control_field_decoding_procedure(&codeblock), 0);
    }
}
