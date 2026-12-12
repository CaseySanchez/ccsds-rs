use crate::protocol_data_unit::canonical_bundle_block::CanonicalBundleBlockError;
use crate::protocol_data_unit::extended_class_of_service_block::ExtendedClassOfServiceBlockError;
use crate::protocol_data_unit::primary_bundle_block::PrimaryBundleBlockError;

pub mod bundle;
pub mod canonical_bundle_blocks;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleError {
    InvalidLength,
    MissingCanonicalBundleBlock,
    MisplacedLastBlock,
    MultipleBundlePayloadBlocks,
    ReplicatedBlockFollowsBundlePayloadBlock,
    AdministrativeRecordRequestsBlockStatusReport,
    MultipleCustodyTransferEnhancementBlocks,
    MultipleExtendedClassOfServiceBlocks,
    ExtendedClassOfServiceBlockFollowsBundlePayloadBlock,
    ExtendedClassOfServiceBlockNotReplicated,
    ExtendedClassOfServiceBlockContainsEndpointIdentifierReferences,
    InvalidOrdinal,
    PrimaryBundleBlockError(PrimaryBundleBlockError),
    CanonicalBundleBlockError(CanonicalBundleBlockError),
    ExtendedClassOfServiceBlockError(ExtendedClassOfServiceBlockError),
}
