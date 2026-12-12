use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod authentication_extension;
pub mod extension;
pub mod extensions;

/// RFC 5326 - 3.1.4 Extensions Field
pub const EXTENSION_TAG_LENGTH: usize = 1;

/// RFC 5326 - 3.1.4 Extensions Field
pub const EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION: u8 = 0x00;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionError {
    InvalidLength,
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}
