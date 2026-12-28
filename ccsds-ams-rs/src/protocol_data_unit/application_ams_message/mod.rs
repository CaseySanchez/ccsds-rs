pub mod application_ams_message_header;
pub mod application_ams_message;
pub mod application_ams_message_mut;
#[cfg(feature = "async")]
pub mod application_ams_message_framing;

use crate::protocol_data_unit::application_ams_message::application_ams_message_header::ApplicationAmsMessageHeaderError;

/// CCSDS 735.1-B-1 - 4.1 General
pub const CHECKSUM_LENGTH: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplicationAmsMessageError {
    InvalidLength,
    ApplicationDataLengthMismatch,
    ChecksumMismatch,
    ApplicationAmsMessageHeaderError(ApplicationAmsMessageHeaderError),
}
