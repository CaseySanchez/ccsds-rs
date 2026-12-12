use crate::protocol_data_unit::bundle_processing_control_flags::BundleProcessingControlFlagsError;
use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

pub mod creation_timestamp;
pub mod primary_bundle_block;

/// RFC 5050 - 4.5.1 Primary Bundle Block
pub const VERSION_LENGTH: usize = 1;

/// RFC 5050 - 4.5.1 Primary Bundle Block
pub const VERSION: u8 = 0x06;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimaryBundleBlockError {
    InvalidLength,
    InvalidVersion,
    InvalidBlockLength,
    InconsistentFragmentFields,
    NullSourceRequestsCustodyTransfer,
    NullSourcePermitsFragmentation,
    NullSourceRequestsStatusReports,
    BundleProcessingControlFlagsError(BundleProcessingControlFlagsError),
    EndpointIdentifierError(EndpointIdentifierError),
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}
