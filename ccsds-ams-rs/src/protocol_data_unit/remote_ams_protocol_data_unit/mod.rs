pub mod envelope_header;
pub mod remote_ams_protocol_data_unit;
pub mod remote_ams_protocol_data_unit_mut;

use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::EnvelopeHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteAmsProtocolDataUnitError {
    InvalidLength,
    LengthOfContentMismatch,
    InvalidLengthOfContent,
    EnvelopeHeaderError(EnvelopeHeaderError),
}
