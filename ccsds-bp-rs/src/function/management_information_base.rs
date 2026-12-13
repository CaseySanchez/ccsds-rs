use crate::protocol_data_unit::bundle::bundle::Bundle;

/// RFC 5050 - 5 Bundle Processing
pub trait ManagementInformationBase {
    /// CCSDS 734.2-B-1 - 5.2 Underlying Communication Service Requirements
    fn node_number(&self) -> u64;

    /// CCSDS 734.2-B-1 - C2 ECOS Block Format
    fn extended_class_of_service_block_type_code(&self) -> u8;

    /// RFC 5050 - 5.1 Generation of Administrative Records
    fn generates_status_reports(&self) -> bool;

    /// RFC 5050 - 5.10 Custody Transfer
    fn accepts_custody(&self, bundle: &Bundle<'_>) -> bool;

    /// RFC 5050 - 5.10.1 Custody Acceptance
    fn custody_transfer_countdown_interval(&self, bundle: &Bundle<'_>) -> Option<u64>;

    /// RFC 5050 - 5.8 Bundle Fragmentation
    fn fragments_bundles(&self) -> bool;
}
