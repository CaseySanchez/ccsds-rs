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

    /// CCSDS 734.2-B-1 - D4.2.2 Requirements
    fn aggregate_custody_signals_enabled(&self) -> bool;

    /// CCSDS 734.2-B-1 - D4.2.2 Requirements
    fn aggregate_custody_signal_maximum_bundle_length(&self) -> usize;

    /// CCSDS 734.2-B-1 - D4.2.2 Requirements
    fn aggregate_custody_signal_maximum_aggregation_time(&self) -> u64;

    /// CCSDS 734.2-B-1 - D4.2.2 Requirements
    fn aggregate_custody_signal_lifetime(&self) -> u64;
}

#[cfg(test)]
mod test {
    use crate::function::management_information_base::ManagementInformationBase;
    use crate::function::test::EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE;
    use crate::function::test::TestManagementInformationBase;

    #[test]
    fn provides_managed_information() {
        let management_information_base = TestManagementInformationBase::new(7);

        assert_eq!(management_information_base.node_number(), 7);
        assert_eq!(management_information_base.extended_class_of_service_block_type_code(), EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE);
        assert!(management_information_base.generates_status_reports());
        assert!(management_information_base.fragments_bundles());
        assert!(!management_information_base.aggregate_custody_signals_enabled());
        assert_eq!(management_information_base.aggregate_custody_signal_maximum_bundle_length(), 256);
        assert_eq!(management_information_base.aggregate_custody_signal_maximum_aggregation_time(), 50);
        assert_eq!(management_information_base.aggregate_custody_signal_lifetime(), 1000);
    }
}
