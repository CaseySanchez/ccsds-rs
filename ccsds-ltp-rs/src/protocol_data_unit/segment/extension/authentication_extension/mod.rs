pub mod authentication_extension;

/// RFC 5327 - 2.1 LTP Authentication
pub const CIPHERSUITE_LENGTH: usize = 1;

/// RFC 5327 - 2.1 LTP Authentication
pub const CIPHERSUITE_HMAC_SHA1_80: u8 = 0;

/// RFC 5327 - 2.1 LTP Authentication
pub const CIPHERSUITE_RSA_SHA256: u8 = 1;

/// RFC 5327 - 2.1 LTP Authentication
pub const CIPHERSUITE_UNASSIGNED_MINIMUM: u8 = 2;

/// RFC 5327 - 2.1 LTP Authentication
pub const CIPHERSUITE_UNASSIGNED_MAXIMUM: u8 = 127;

/// RFC 5327 - 2.1 LTP Authentication
pub const CIPHERSUITE_RESERVED_MINIMUM: u8 = 128;

/// RFC 5327 - 2.1 LTP Authentication
pub const CIPHERSUITE_RESERVED_MAXIMUM: u8 = 191;

/// RFC 5327 - 2.1 LTP Authentication
pub const CIPHERSUITE_PRIVATE_OR_EXPERIMENTAL_USE_MINIMUM: u8 = 192;

/// RFC 5327 - 2.1 LTP Authentication
pub const CIPHERSUITE_PRIVATE_OR_EXPERIMENTAL_USE_MAXIMUM: u8 = 254;

/// RFC 5327 - 2.1 LTP Authentication
pub const CIPHERSUITE_NULL: u8 = 255;

/// RFC 5327 - 2.1 LTP Authentication
pub const HMAC_SHA1_80_AUTHENTICATION_VALUE_LENGTH: usize = 10;

/// RFC 5327 - 2.1 LTP Authentication
pub const NULL_CIPHERSUITE_HMAC_KEY: [u8; 20] = [0xC3, 0x7B, 0x7E, 0x64, 0x92, 0x58, 0x43, 0x40, 0xBE, 0xD1, 0x22, 0x07, 0x80, 0x89, 0x41, 0x15, 0x50, 0x68, 0xF7, 0x38];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthenticationExtensionError {
    InvalidLength,
}

/// RFC 5327 - 2.1 LTP Authentication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ciphersuite {
    HmacSha1_80,
    RsaSha256,
    Unassigned(u8),
    Reserved(u8),
    PrivateOrExperimentalUse(u8),
    Null,
}

impl From<u8> for Ciphersuite {
    fn from(value: u8) -> Self {
        match value {
            CIPHERSUITE_HMAC_SHA1_80 => Ciphersuite::HmacSha1_80,
            CIPHERSUITE_RSA_SHA256 => Ciphersuite::RsaSha256,
            CIPHERSUITE_UNASSIGNED_MINIMUM..=CIPHERSUITE_UNASSIGNED_MAXIMUM => Ciphersuite::Unassigned(value),
            CIPHERSUITE_RESERVED_MINIMUM..=CIPHERSUITE_RESERVED_MAXIMUM => Ciphersuite::Reserved(value),
            CIPHERSUITE_PRIVATE_OR_EXPERIMENTAL_USE_MINIMUM..=CIPHERSUITE_PRIVATE_OR_EXPERIMENTAL_USE_MAXIMUM => Ciphersuite::PrivateOrExperimentalUse(value),
            CIPHERSUITE_NULL => Ciphersuite::Null,
        }
    }
}

impl From<Ciphersuite> for u8 {
    fn from(value: Ciphersuite) -> Self {
        match value {
            Ciphersuite::HmacSha1_80 => CIPHERSUITE_HMAC_SHA1_80,
            Ciphersuite::RsaSha256 => CIPHERSUITE_RSA_SHA256,
            Ciphersuite::Unassigned(value) => value,
            Ciphersuite::Reserved(value) => value,
            Ciphersuite::PrivateOrExperimentalUse(value) => value,
            Ciphersuite::Null => CIPHERSUITE_NULL,
        }
    }
}
