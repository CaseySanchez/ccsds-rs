use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod dictionary;
pub mod dictionary_mut;
pub mod endpoint_identifier;
pub mod endpoint_identifier_reference;
pub mod endpoint_identifier_references;
pub mod interplanetary_network_endpoint_identifier;

/// RFC 5050 - 4.4 Endpoint IDs
pub const SCHEME_NAME_MAXIMUM_LENGTH: usize = 1023;

/// RFC 5050 - 4.4 Endpoint IDs
pub const SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH: usize = 1023;

/// RFC 5050 - 4.4 Endpoint IDs
pub const SCHEME_NAME_DTN: &[u8] = b"dtn";

/// RFC 5050 - 4.4 Endpoint IDs
pub const SCHEME_SPECIFIC_PART_NONE: &[u8] = b"none";

/// RFC 5050 - 4.4 Endpoint IDs
pub const SCHEME_NAME_DELIMITER: u8 = b':';

/// RFC 5050 - 4.4 Endpoint IDs
pub const DICTIONARY_STRING_TERMINATOR: u8 = 0;

/// RFC 6260 - 2.1 Constraints
pub const SCHEME_NAME_IPN: &[u8] = b"ipn";

/// RFC 6260 - 2.1 Constraints
pub const NODE_NUMBER_DELIMITER: u8 = b'.';

/// RFC 6260 - 2.1 Constraints
pub const NODE_NUMBER_MINIMUM: u64 = 1;

/// RFC 6260 - 2.1 Constraints
pub const NODE_NUMBER_NULL_ENDPOINT: u64 = 0;

/// RFC 6260 - 2.2 Method
pub const SERVICE_NUMBER_NULL_ENDPOINT: u64 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointIdentifierError {
    InvalidLength,
    InvalidSchemeName,
    InvalidSchemeSpecificPart,
    InvalidNodeNumber,
    InvalidOffset,
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}
