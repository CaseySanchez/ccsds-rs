use core::convert::Infallible;

use crate::protocol_data_unit::segment::extension::authentication_extension::Ciphersuite;
use crate::protocol_data_unit::segment::segment_header::SegmentHeaderError;
use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod licklider_transmission_protocol_authentication;

/// RFC 5327 - 2.1 LTP Authentication
pub trait AuthenticationCryptography {
    type Error;

    /// RFC 5327 - 2.1 LTP Authentication
    fn authentication_value_length(&self, ciphersuite: Ciphersuite, key: &[u8]) -> Option<usize>;

    /// RFC 5327 - 2.1 LTP Authentication
    fn generate(&mut self, ciphersuite: Ciphersuite, key: &[u8], input: &[u8], authentication_value: &mut [u8]) -> Result<(), Self::Error>;

    /// RFC 5327 - 2.1 LTP Authentication
    fn verify(&mut self, ciphersuite: Ciphersuite, key: &[u8], input: &[u8], authentication_value: &[u8]) -> bool;
}

/// RFC 5327 - 2.1 LTP Authentication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthenticationStatus {
    Unauthenticated,
    Authenticated,
    Rejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LickliderTransmissionProtocolAuthenticationError<CryptographyError = Infallible> {
    NoAuthenticationKey,
    ExtensionsPresent,
    InvalidLength,
    SegmentHeaderError(SegmentHeaderError),
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
    CryptographyError(CryptographyError),
}
