pub mod frame_security_report;
pub mod frame_security_report_mut;

/// CCSDS 355.1-B-1 - 4.2.2.1 General
pub const FRAME_SECURITY_REPORT_LENGTH: usize = 4;

/// CCSDS 355.1-B-1 - 4.2.2.2 Control Word Type
pub const CONTROL_WORD_TYPE_FRAME_SECURITY_REPORT: u8 = 0b1;

/// CCSDS 355.1-B-1 - 4.2.2.3 FSR Version Number
pub const FRAME_SECURITY_REPORT_VERSION_NUMBER_VERSION_1: u8 = 0b100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameSecurityReportError {
    InvalidLength,
    InvalidControlWordType,
    InvalidFrameSecurityReportVersionNumber,
}
