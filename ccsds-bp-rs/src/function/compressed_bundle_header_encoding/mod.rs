use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::primary_bundle_block::PrimaryBundleBlockError;

pub mod compressed_bundle_header_encoding;

/// RFC 6260 - 2.1 Constraints
pub const SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH: usize = 41;

/// RFC 6260 - 2.1 Constraints
pub const DICTIONARY_MAXIMUM_LENGTH: usize = 4 * (4 + SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH + 1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressedBundleHeaderEncodingError {
    EndpointIdentifierNotConformant,
    DictionaryNotConformant,
    DictionaryPresent,
    PrimaryBundleBlockError(PrimaryBundleBlockError),
    EndpointIdentifierError(EndpointIdentifierError),
}
