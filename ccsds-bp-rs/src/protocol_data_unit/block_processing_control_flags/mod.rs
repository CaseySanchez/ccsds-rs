pub mod block_processing_control_flags;

/// RFC 5050 - 4.3 Block Processing Control Flags
pub const BLOCK_MUST_BE_REPLICATED_IN_EVERY_FRAGMENT_BIT: u32 = 0;

/// RFC 5050 - 4.3 Block Processing Control Flags
pub const TRANSMIT_STATUS_REPORT_IF_BLOCK_CANNOT_BE_PROCESSED_BIT: u32 = 1;

/// RFC 5050 - 4.3 Block Processing Control Flags
pub const DELETE_BUNDLE_IF_BLOCK_CANNOT_BE_PROCESSED_BIT: u32 = 2;

/// RFC 5050 - 4.3 Block Processing Control Flags
pub const LAST_BLOCK_BIT: u32 = 3;

/// RFC 5050 - 4.3 Block Processing Control Flags
pub const DISCARD_BLOCK_IF_IT_CANNOT_BE_PROCESSED_BIT: u32 = 4;

/// RFC 5050 - 4.3 Block Processing Control Flags
pub const BLOCK_WAS_FORWARDED_WITHOUT_BEING_PROCESSED_BIT: u32 = 5;

/// RFC 5050 - 4.3 Block Processing Control Flags
pub const BLOCK_CONTAINS_AN_ENDPOINT_IDENTIFIER_REFERENCE_FIELD_BIT: u32 = 6;

