pub mod frame_error_control_field;
pub mod frame_error_control_field_mut;

/// CCSDS 732.1-B-3 - 4.1.6.2 General
pub const FRAME_ERROR_CONTROL_FIELD_LENGTH: usize = 2;

/// CCSDS 732.1-B-3 - B1.1 CRC-16 FECF Encoding Procedure
pub const GENERATING_POLYNOMIAL: u16 = 0x1021;

/// CCSDS 732.1-B-3 - B1.1 CRC-16 FECF Encoding Procedure
pub const PRESETTING_POLYNOMIAL: u16 = 0xFFFF;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameErrorControlFieldError {
    InvalidLength,
}
