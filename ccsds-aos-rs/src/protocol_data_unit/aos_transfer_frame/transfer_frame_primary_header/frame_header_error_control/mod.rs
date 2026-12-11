pub mod frame_header_error_control;
pub mod frame_header_error_control_mut;
pub mod reed_solomon_code;

/// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
pub const FRAME_HEADER_ERROR_CONTROL_LENGTH: usize = 2;

/// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
pub const FIELD_GENERATOR_POLYNOMIAL: u8 = 0b1_0011;

/// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
pub const CODE_GENERATOR_POLYNOMIAL: [u8; 5] = [0b0001, 0b1000, 0b0010, 0b1000, 0b0001];

/// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
pub const FIRST_ROOT_EXPONENT: u32 = 6;

/// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
pub const SYMBOL_ERROR_CORRECTION_CAPABILITY: usize = 2;

/// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
pub const SYSTEMATIC_SYMBOLS: usize = 6;

/// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
pub const PARITY_SYMBOLS: usize = 4;

/// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
pub const CODEWORD_SYMBOLS: usize = SYSTEMATIC_SYMBOLS + PARITY_SYMBOLS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameHeaderErrorControlError {
    InvalidLength,
    UncorrectableErrors,
}
