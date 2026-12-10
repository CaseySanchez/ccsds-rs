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
