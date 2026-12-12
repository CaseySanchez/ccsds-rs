use crate::protocol_data_unit::bundle_processing_control_flags::ACKNOWLEDGEMENT_BY_APPLICATION_IS_REQUESTED_BIT;
use crate::protocol_data_unit::bundle_processing_control_flags::APPLICATION_DATA_UNIT_IS_AN_ADMINISTRATIVE_RECORD_BIT;
use crate::protocol_data_unit::bundle_processing_control_flags::BUNDLE_IS_A_FRAGMENT_BIT;
use crate::protocol_data_unit::bundle_processing_control_flags::BUNDLE_MUST_NOT_BE_FRAGMENTED_BIT;
use crate::protocol_data_unit::bundle_processing_control_flags::BundleProcessingControlFlagsError;
use crate::protocol_data_unit::bundle_processing_control_flags::CUSTODY_TRANSFER_IS_REQUESTED_BIT;
use crate::protocol_data_unit::bundle_processing_control_flags::DESTINATION_ENDPOINT_IS_A_SINGLETON_BIT;
use crate::protocol_data_unit::bundle_processing_control_flags::PRIORITY_MASK;
use crate::protocol_data_unit::bundle_processing_control_flags::PRIORITY_RESERVED;
use crate::protocol_data_unit::bundle_processing_control_flags::PRIORITY_SHIFT;
use crate::protocol_data_unit::bundle_processing_control_flags::Priority;
use crate::protocol_data_unit::bundle_processing_control_flags::REQUEST_REPORTING_OF_BUNDLE_DELETION_BIT;
use crate::protocol_data_unit::bundle_processing_control_flags::REQUEST_REPORTING_OF_BUNDLE_DELIVERY_BIT;
use crate::protocol_data_unit::bundle_processing_control_flags::REQUEST_REPORTING_OF_BUNDLE_FORWARDING_BIT;
use crate::protocol_data_unit::bundle_processing_control_flags::REQUEST_REPORTING_OF_BUNDLE_RECEPTION_BIT;
use crate::protocol_data_unit::bundle_processing_control_flags::REQUEST_REPORTING_OF_CUSTODY_ACCEPTANCE_BIT;

/// RFC 5050 - 4.2 Bundle Processing Control Flags
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BundleProcessingControlFlags {
    pub value: u64,
}

impl BundleProcessingControlFlags {
    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn new(value: u64) -> Self {
        Self { value }
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn bundle_is_a_fragment(&self) -> bool {
        let mut bundle_is_a_fragment = 0u64;

        bundle_is_a_fragment |= (self.value >> BUNDLE_IS_A_FRAGMENT_BIT) & 1;

        bundle_is_a_fragment != 0
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_bundle_is_a_fragment(&mut self, bundle_is_a_fragment: bool) {
        self.value &= !(1 << BUNDLE_IS_A_FRAGMENT_BIT);
        self.value |= u64::from(bundle_is_a_fragment) << BUNDLE_IS_A_FRAGMENT_BIT;
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn application_data_unit_is_an_administrative_record(&self) -> bool {
        let mut application_data_unit_is_an_administrative_record = 0u64;

        application_data_unit_is_an_administrative_record |= (self.value >> APPLICATION_DATA_UNIT_IS_AN_ADMINISTRATIVE_RECORD_BIT) & 1;

        application_data_unit_is_an_administrative_record != 0
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_application_data_unit_is_an_administrative_record(&mut self, application_data_unit_is_an_administrative_record: bool) {
        self.value &= !(1 << APPLICATION_DATA_UNIT_IS_AN_ADMINISTRATIVE_RECORD_BIT);
        self.value |= u64::from(application_data_unit_is_an_administrative_record) << APPLICATION_DATA_UNIT_IS_AN_ADMINISTRATIVE_RECORD_BIT;
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn bundle_must_not_be_fragmented(&self) -> bool {
        let mut bundle_must_not_be_fragmented = 0u64;

        bundle_must_not_be_fragmented |= (self.value >> BUNDLE_MUST_NOT_BE_FRAGMENTED_BIT) & 1;

        bundle_must_not_be_fragmented != 0
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_bundle_must_not_be_fragmented(&mut self, bundle_must_not_be_fragmented: bool) {
        self.value &= !(1 << BUNDLE_MUST_NOT_BE_FRAGMENTED_BIT);
        self.value |= u64::from(bundle_must_not_be_fragmented) << BUNDLE_MUST_NOT_BE_FRAGMENTED_BIT;
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn custody_transfer_is_requested(&self) -> bool {
        let mut custody_transfer_is_requested = 0u64;

        custody_transfer_is_requested |= (self.value >> CUSTODY_TRANSFER_IS_REQUESTED_BIT) & 1;

        custody_transfer_is_requested != 0
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_custody_transfer_is_requested(&mut self, custody_transfer_is_requested: bool) {
        self.value &= !(1 << CUSTODY_TRANSFER_IS_REQUESTED_BIT);
        self.value |= u64::from(custody_transfer_is_requested) << CUSTODY_TRANSFER_IS_REQUESTED_BIT;
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn destination_endpoint_is_a_singleton(&self) -> bool {
        let mut destination_endpoint_is_a_singleton = 0u64;

        destination_endpoint_is_a_singleton |= (self.value >> DESTINATION_ENDPOINT_IS_A_SINGLETON_BIT) & 1;

        destination_endpoint_is_a_singleton != 0
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_destination_endpoint_is_a_singleton(&mut self, destination_endpoint_is_a_singleton: bool) {
        self.value &= !(1 << DESTINATION_ENDPOINT_IS_A_SINGLETON_BIT);
        self.value |= u64::from(destination_endpoint_is_a_singleton) << DESTINATION_ENDPOINT_IS_A_SINGLETON_BIT;
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn acknowledgement_by_application_is_requested(&self) -> bool {
        let mut acknowledgement_by_application_is_requested = 0u64;

        acknowledgement_by_application_is_requested |= (self.value >> ACKNOWLEDGEMENT_BY_APPLICATION_IS_REQUESTED_BIT) & 1;

        acknowledgement_by_application_is_requested != 0
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_acknowledgement_by_application_is_requested(&mut self, acknowledgement_by_application_is_requested: bool) {
        self.value &= !(1 << ACKNOWLEDGEMENT_BY_APPLICATION_IS_REQUESTED_BIT);
        self.value |= u64::from(acknowledgement_by_application_is_requested) << ACKNOWLEDGEMENT_BY_APPLICATION_IS_REQUESTED_BIT;
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn request_reporting_of_bundle_reception(&self) -> bool {
        let mut request_reporting_of_bundle_reception = 0u64;

        request_reporting_of_bundle_reception |= (self.value >> REQUEST_REPORTING_OF_BUNDLE_RECEPTION_BIT) & 1;

        request_reporting_of_bundle_reception != 0
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_request_reporting_of_bundle_reception(&mut self, request_reporting_of_bundle_reception: bool) {
        self.value &= !(1 << REQUEST_REPORTING_OF_BUNDLE_RECEPTION_BIT);
        self.value |= u64::from(request_reporting_of_bundle_reception) << REQUEST_REPORTING_OF_BUNDLE_RECEPTION_BIT;
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn request_reporting_of_custody_acceptance(&self) -> bool {
        let mut request_reporting_of_custody_acceptance = 0u64;

        request_reporting_of_custody_acceptance |= (self.value >> REQUEST_REPORTING_OF_CUSTODY_ACCEPTANCE_BIT) & 1;

        request_reporting_of_custody_acceptance != 0
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_request_reporting_of_custody_acceptance(&mut self, request_reporting_of_custody_acceptance: bool) {
        self.value &= !(1 << REQUEST_REPORTING_OF_CUSTODY_ACCEPTANCE_BIT);
        self.value |= u64::from(request_reporting_of_custody_acceptance) << REQUEST_REPORTING_OF_CUSTODY_ACCEPTANCE_BIT;
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn request_reporting_of_bundle_forwarding(&self) -> bool {
        let mut request_reporting_of_bundle_forwarding = 0u64;

        request_reporting_of_bundle_forwarding |= (self.value >> REQUEST_REPORTING_OF_BUNDLE_FORWARDING_BIT) & 1;

        request_reporting_of_bundle_forwarding != 0
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_request_reporting_of_bundle_forwarding(&mut self, request_reporting_of_bundle_forwarding: bool) {
        self.value &= !(1 << REQUEST_REPORTING_OF_BUNDLE_FORWARDING_BIT);
        self.value |= u64::from(request_reporting_of_bundle_forwarding) << REQUEST_REPORTING_OF_BUNDLE_FORWARDING_BIT;
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn request_reporting_of_bundle_delivery(&self) -> bool {
        let mut request_reporting_of_bundle_delivery = 0u64;

        request_reporting_of_bundle_delivery |= (self.value >> REQUEST_REPORTING_OF_BUNDLE_DELIVERY_BIT) & 1;

        request_reporting_of_bundle_delivery != 0
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_request_reporting_of_bundle_delivery(&mut self, request_reporting_of_bundle_delivery: bool) {
        self.value &= !(1 << REQUEST_REPORTING_OF_BUNDLE_DELIVERY_BIT);
        self.value |= u64::from(request_reporting_of_bundle_delivery) << REQUEST_REPORTING_OF_BUNDLE_DELIVERY_BIT;
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn request_reporting_of_bundle_deletion(&self) -> bool {
        let mut request_reporting_of_bundle_deletion = 0u64;

        request_reporting_of_bundle_deletion |= (self.value >> REQUEST_REPORTING_OF_BUNDLE_DELETION_BIT) & 1;

        request_reporting_of_bundle_deletion != 0
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_request_reporting_of_bundle_deletion(&mut self, request_reporting_of_bundle_deletion: bool) {
        self.value &= !(1 << REQUEST_REPORTING_OF_BUNDLE_DELETION_BIT);
        self.value |= u64::from(request_reporting_of_bundle_deletion) << REQUEST_REPORTING_OF_BUNDLE_DELETION_BIT;
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn priority(&self) -> Priority {
        let mut priority = 0u8;

        priority |= ((self.value & PRIORITY_MASK) >> PRIORITY_SHIFT) as u8;

        match Priority::try_from(priority) {
            Ok(priority) => priority,
            Err(_) => unreachable!(),
        }
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn set_priority(&mut self, priority: Priority) -> Result<(), BundleProcessingControlFlagsError> {
        let priority = u8::from(priority);

        if priority > PRIORITY_RESERVED {
            return Err(BundleProcessingControlFlagsError::InvalidPriority);
        }

        self.value &= !PRIORITY_MASK;
        self.value |= u64::from(priority) << PRIORITY_SHIFT;

        Ok(())
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn requests_status_reports(&self) -> bool {
        self.request_reporting_of_bundle_reception()
            || self.request_reporting_of_custody_acceptance()
            || self.request_reporting_of_bundle_forwarding()
            || self.request_reporting_of_bundle_delivery()
            || self.request_reporting_of_bundle_deletion()
    }

    /// RFC 5050 - 4.2 Bundle Processing Control Flags
    pub fn validate(&self) -> Result<(), BundleProcessingControlFlagsError> {
        if self.application_data_unit_is_an_administrative_record() {
            if self.custody_transfer_is_requested() {
                return Err(BundleProcessingControlFlagsError::AdministrativeRecordRequestsCustodyTransfer);
            }

            if self.requests_status_reports() {
                return Err(BundleProcessingControlFlagsError::AdministrativeRecordRequestsStatusReports);
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::bundle_processing_control_flags::BundleProcessingControlFlagsError;
    use crate::protocol_data_unit::bundle_processing_control_flags::Priority;
    use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;

    #[test]
    fn reads_each_flag_position() {
        let flags = BundleProcessingControlFlags::new((1 << 0) | (1 << 3) | (1 << 4) | (0b10 << 7) | (1 << 17));

        assert!(flags.bundle_is_a_fragment());
        assert!(!flags.application_data_unit_is_an_administrative_record());
        assert!(!flags.bundle_must_not_be_fragmented());
        assert!(flags.custody_transfer_is_requested());
        assert!(flags.destination_endpoint_is_a_singleton());
        assert!(!flags.acknowledgement_by_application_is_requested());
        assert_eq!(flags.priority(), Priority::Expedited);
        assert!(!flags.request_reporting_of_bundle_reception());
        assert!(flags.request_reporting_of_bundle_delivery());
        assert!(flags.requests_status_reports());
    }

    #[test]
    fn writes_each_flag_position() {
        let mut flags = BundleProcessingControlFlags::default();

        flags.set_application_data_unit_is_an_administrative_record(true);
        flags.set_bundle_must_not_be_fragmented(true);
        flags.set_acknowledgement_by_application_is_requested(true);
        flags.set_request_reporting_of_bundle_reception(true);
        flags.set_request_reporting_of_custody_acceptance(true);
        flags.set_request_reporting_of_bundle_forwarding(true);
        flags.set_request_reporting_of_bundle_deletion(true);
        assert_eq!(flags.set_priority(Priority::Normal), Ok(()));
        assert_eq!(flags.value, (1 << 1) | (1 << 2) | (1 << 5) | (0b01 << 7) | (1 << 14) | (1 << 15) | (1 << 16) | (1 << 18));

        flags.set_request_reporting_of_bundle_reception(false);
        assert_eq!(flags.set_priority(Priority::Reserved(3)), Ok(()));
        assert_eq!(flags.priority(), Priority::Reserved(3));
        assert!(!flags.request_reporting_of_bundle_reception());
        assert_eq!(flags.set_priority(Priority::Reserved(4)), Err(BundleProcessingControlFlagsError::InvalidPriority));
    }

    #[test]
    fn orders_priorities() {
        assert!(Priority::Bulk < Priority::Normal);
        assert!(Priority::Normal < Priority::Expedited);
        assert_eq!(Priority::try_from(4), Err(BundleProcessingControlFlagsError::InvalidPriority));
    }

    #[test]
    fn rejects_administrative_records_requesting_custody_or_reports() {
        let mut flags = BundleProcessingControlFlags::default();

        flags.set_application_data_unit_is_an_administrative_record(true);
        assert_eq!(flags.validate(), Ok(()));

        flags.set_custody_transfer_is_requested(true);
        assert_eq!(flags.validate(), Err(BundleProcessingControlFlagsError::AdministrativeRecordRequestsCustodyTransfer));

        flags.set_custody_transfer_is_requested(false);
        flags.set_request_reporting_of_bundle_deletion(true);
        assert_eq!(flags.validate(), Err(BundleProcessingControlFlagsError::AdministrativeRecordRequestsStatusReports));
    }
}
