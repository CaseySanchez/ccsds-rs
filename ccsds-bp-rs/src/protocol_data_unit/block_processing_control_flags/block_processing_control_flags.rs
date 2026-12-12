use crate::protocol_data_unit::block_processing_control_flags::BLOCK_CONTAINS_AN_ENDPOINT_IDENTIFIER_REFERENCE_FIELD_BIT;
use crate::protocol_data_unit::block_processing_control_flags::BLOCK_MUST_BE_REPLICATED_IN_EVERY_FRAGMENT_BIT;
use crate::protocol_data_unit::block_processing_control_flags::BLOCK_WAS_FORWARDED_WITHOUT_BEING_PROCESSED_BIT;
use crate::protocol_data_unit::block_processing_control_flags::DELETE_BUNDLE_IF_BLOCK_CANNOT_BE_PROCESSED_BIT;
use crate::protocol_data_unit::block_processing_control_flags::DISCARD_BLOCK_IF_IT_CANNOT_BE_PROCESSED_BIT;
use crate::protocol_data_unit::block_processing_control_flags::LAST_BLOCK_BIT;
use crate::protocol_data_unit::block_processing_control_flags::TRANSMIT_STATUS_REPORT_IF_BLOCK_CANNOT_BE_PROCESSED_BIT;

/// RFC 5050 - 4.3 Block Processing Control Flags
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BlockProcessingControlFlags {
    pub value: u64,
}

impl BlockProcessingControlFlags {
    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn new(value: u64) -> Self {
        Self { value }
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn block_must_be_replicated_in_every_fragment(&self) -> bool {
        let mut block_must_be_replicated_in_every_fragment = 0u64;

        block_must_be_replicated_in_every_fragment |= (self.value >> BLOCK_MUST_BE_REPLICATED_IN_EVERY_FRAGMENT_BIT) & 1;

        block_must_be_replicated_in_every_fragment != 0
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn set_block_must_be_replicated_in_every_fragment(&mut self, block_must_be_replicated_in_every_fragment: bool) {
        self.value &= !(1 << BLOCK_MUST_BE_REPLICATED_IN_EVERY_FRAGMENT_BIT);
        self.value |= u64::from(block_must_be_replicated_in_every_fragment) << BLOCK_MUST_BE_REPLICATED_IN_EVERY_FRAGMENT_BIT;
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn transmit_status_report_if_block_cannot_be_processed(&self) -> bool {
        let mut transmit_status_report_if_block_cannot_be_processed = 0u64;

        transmit_status_report_if_block_cannot_be_processed |= (self.value >> TRANSMIT_STATUS_REPORT_IF_BLOCK_CANNOT_BE_PROCESSED_BIT) & 1;

        transmit_status_report_if_block_cannot_be_processed != 0
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn set_transmit_status_report_if_block_cannot_be_processed(&mut self, transmit_status_report_if_block_cannot_be_processed: bool) {
        self.value &= !(1 << TRANSMIT_STATUS_REPORT_IF_BLOCK_CANNOT_BE_PROCESSED_BIT);
        self.value |= u64::from(transmit_status_report_if_block_cannot_be_processed) << TRANSMIT_STATUS_REPORT_IF_BLOCK_CANNOT_BE_PROCESSED_BIT;
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn delete_bundle_if_block_cannot_be_processed(&self) -> bool {
        let mut delete_bundle_if_block_cannot_be_processed = 0u64;

        delete_bundle_if_block_cannot_be_processed |= (self.value >> DELETE_BUNDLE_IF_BLOCK_CANNOT_BE_PROCESSED_BIT) & 1;

        delete_bundle_if_block_cannot_be_processed != 0
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn set_delete_bundle_if_block_cannot_be_processed(&mut self, delete_bundle_if_block_cannot_be_processed: bool) {
        self.value &= !(1 << DELETE_BUNDLE_IF_BLOCK_CANNOT_BE_PROCESSED_BIT);
        self.value |= u64::from(delete_bundle_if_block_cannot_be_processed) << DELETE_BUNDLE_IF_BLOCK_CANNOT_BE_PROCESSED_BIT;
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn last_block(&self) -> bool {
        let mut last_block = 0u64;

        last_block |= (self.value >> LAST_BLOCK_BIT) & 1;

        last_block != 0
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn set_last_block(&mut self, last_block: bool) {
        self.value &= !(1 << LAST_BLOCK_BIT);
        self.value |= u64::from(last_block) << LAST_BLOCK_BIT;
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn discard_block_if_it_cannot_be_processed(&self) -> bool {
        let mut discard_block_if_it_cannot_be_processed = 0u64;

        discard_block_if_it_cannot_be_processed |= (self.value >> DISCARD_BLOCK_IF_IT_CANNOT_BE_PROCESSED_BIT) & 1;

        discard_block_if_it_cannot_be_processed != 0
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn set_discard_block_if_it_cannot_be_processed(&mut self, discard_block_if_it_cannot_be_processed: bool) {
        self.value &= !(1 << DISCARD_BLOCK_IF_IT_CANNOT_BE_PROCESSED_BIT);
        self.value |= u64::from(discard_block_if_it_cannot_be_processed) << DISCARD_BLOCK_IF_IT_CANNOT_BE_PROCESSED_BIT;
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn block_was_forwarded_without_being_processed(&self) -> bool {
        let mut block_was_forwarded_without_being_processed = 0u64;

        block_was_forwarded_without_being_processed |= (self.value >> BLOCK_WAS_FORWARDED_WITHOUT_BEING_PROCESSED_BIT) & 1;

        block_was_forwarded_without_being_processed != 0
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn set_block_was_forwarded_without_being_processed(&mut self, block_was_forwarded_without_being_processed: bool) {
        self.value &= !(1 << BLOCK_WAS_FORWARDED_WITHOUT_BEING_PROCESSED_BIT);
        self.value |= u64::from(block_was_forwarded_without_being_processed) << BLOCK_WAS_FORWARDED_WITHOUT_BEING_PROCESSED_BIT;
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn block_contains_an_endpoint_identifier_reference_field(&self) -> bool {
        let mut block_contains_an_endpoint_identifier_reference_field = 0u64;

        block_contains_an_endpoint_identifier_reference_field |= (self.value >> BLOCK_CONTAINS_AN_ENDPOINT_IDENTIFIER_REFERENCE_FIELD_BIT) & 1;

        block_contains_an_endpoint_identifier_reference_field != 0
    }

    /// RFC 5050 - 4.3 Block Processing Control Flags
    pub fn set_block_contains_an_endpoint_identifier_reference_field(&mut self, block_contains_an_endpoint_identifier_reference_field: bool) {
        self.value &= !(1 << BLOCK_CONTAINS_AN_ENDPOINT_IDENTIFIER_REFERENCE_FIELD_BIT);
        self.value |= u64::from(block_contains_an_endpoint_identifier_reference_field) << BLOCK_CONTAINS_AN_ENDPOINT_IDENTIFIER_REFERENCE_FIELD_BIT;
    }

}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::block_processing_control_flags::block_processing_control_flags::BlockProcessingControlFlags;

    #[test]
    fn reads_each_flag_position() {
        let flags = BlockProcessingControlFlags::new(0b101_0101);

        assert!(flags.block_must_be_replicated_in_every_fragment());
        assert!(!flags.transmit_status_report_if_block_cannot_be_processed());
        assert!(flags.delete_bundle_if_block_cannot_be_processed());
        assert!(!flags.last_block());
        assert!(flags.discard_block_if_it_cannot_be_processed());
        assert!(!flags.block_was_forwarded_without_being_processed());
        assert!(flags.block_contains_an_endpoint_identifier_reference_field());
    }

    #[test]
    fn writes_each_flag_position() {
        let mut flags = BlockProcessingControlFlags::new(0b101_0101);

        flags.set_block_must_be_replicated_in_every_fragment(false);
        flags.set_transmit_status_report_if_block_cannot_be_processed(true);
        flags.set_delete_bundle_if_block_cannot_be_processed(false);
        flags.set_last_block(true);
        flags.set_discard_block_if_it_cannot_be_processed(false);
        flags.set_block_was_forwarded_without_being_processed(true);
        flags.set_block_contains_an_endpoint_identifier_reference_field(false);
        assert_eq!(flags.value, 0b010_1010);
    }
}
