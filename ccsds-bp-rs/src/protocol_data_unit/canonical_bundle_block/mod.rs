use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod canonical_bundle_block;

/// RFC 5050 - 4.5.2 Canonical Bundle Block Format
pub const BLOCK_TYPE_CODE_LENGTH: usize = 1;

/// RFC 5050 - 4.5.2 Canonical Bundle Block Format
pub const BLOCK_TYPE_CODE_BUNDLE_PAYLOAD_BLOCK: u8 = 1;

/// RFC 5050 - 4.5.2 Canonical Bundle Block Format
pub const BLOCK_TYPE_CODE_PRIVATE_MINIMUM: u8 = 192;

/// RFC 5050 - 4.5.2 Canonical Bundle Block Format
pub const BLOCK_TYPE_CODE_PRIVATE_MAXIMUM: u8 = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanonicalBundleBlockError {
    InvalidLength,
    InconsistentEndpointIdentifierReferences,
    BundlePayloadBlockContainsEndpointIdentifierReferences,
    EndpointIdentifierError(EndpointIdentifierError),
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}
