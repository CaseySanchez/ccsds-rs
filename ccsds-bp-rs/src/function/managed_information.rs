use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
use crate::protocol_data_unit::bundle_processing_control_flags::Priority;

/// CCSDS 734.2-B-1 - F2 Bundle State Information
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cumulative {
    pub bundles: u64,
    pub bytes: u64,
}

impl Cumulative {
    /// CCSDS 734.2-B-1 - F2 Bundle State Information
    pub fn add(&mut self, bytes: usize) {
        self.bundles = self.bundles.wrapping_add(1);
        self.bytes = self.bytes.wrapping_add(bytes as u64);
    }
}

/// CCSDS 734.2-B-1 - F1 Basic Requirements
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ManagedInformation {
    pub bulk_bundles_sourced: Cumulative,
    pub normal_bundles_sourced: Cumulative,
    pub expedited_bundles_sourced: Cumulative,
    pub fragmentation: u64,
    pub number_of_fragments: u64,
    pub no_information_deletions: u64,
    pub expired_deletions: u64,
    pub unidirectional_forwarded_deletions: u64,
    pub cancellation_deletions: u64,
    pub no_storage_deletions: u64,
    pub bad_endpoint_identifier_deletions: u64,
    pub no_route_deletions: u64,
    pub no_timely_contact_deletions: u64,
    pub bad_block_deletions: u64,
    pub bytes_deleted: u64,
    pub failed_custody_transfers: Cumulative,
    pub failed_forwards: Cumulative,
    pub abandoned_delivery: Cumulative,
    pub discarded_bundles: Cumulative,
    pub registration_count: u64,
}

impl ManagedInformation {
    /// CCSDS 734.2-B-1 - F2 Bundle State Information
    pub fn record_sourced(&mut self, priority: Priority, bytes: usize) {
        match priority {
            Priority::Bulk => self.bulk_bundles_sourced.add(bytes),
            Priority::Normal => self.normal_bundles_sourced.add(bytes),
            Priority::Expedited => self.expedited_bundles_sourced.add(bytes),
            Priority::Reserved(_) => {},
        }
    }

    /// CCSDS 734.2-B-1 - F3 Node Error and Reporting Information
    pub fn record_deletion(&mut self, reason_code: StatusReportReasonCode, bytes: usize) {
        let deletions = match reason_code {
            StatusReportReasonCode::NoAdditionalInformation => &mut self.no_information_deletions,
            StatusReportReasonCode::LifetimeExpired => &mut self.expired_deletions,
            StatusReportReasonCode::ForwardedOverUnidirectionalLink => &mut self.unidirectional_forwarded_deletions,
            StatusReportReasonCode::TransmissionCanceled => &mut self.cancellation_deletions,
            StatusReportReasonCode::DepletedStorage => &mut self.no_storage_deletions,
            StatusReportReasonCode::DestinationEndpointIdentifierUnintelligible => &mut self.bad_endpoint_identifier_deletions,
            StatusReportReasonCode::NoKnownRouteToDestinationFromHere => &mut self.no_route_deletions,
            StatusReportReasonCode::NoTimelyContactWithNextNodeOnRoute => &mut self.no_timely_contact_deletions,
            StatusReportReasonCode::BlockUnintelligible => &mut self.bad_block_deletions,
            StatusReportReasonCode::Reserved(_) => &mut self.no_information_deletions,
        };

        *deletions = deletions.wrapping_add(1);
        self.bytes_deleted = self.bytes_deleted.wrapping_add(bytes as u64);
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_information::Cumulative;
    use crate::function::managed_information::ManagedInformation;
    use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
    use crate::protocol_data_unit::bundle_processing_control_flags::Priority;

    #[test]
    fn records_sourced_bundles_by_priority() {
        let mut managed_information = ManagedInformation::default();

        managed_information.record_sourced(Priority::Expedited, 10);
        managed_information.record_sourced(Priority::Expedited, 5);
        managed_information.record_sourced(Priority::Bulk, 1);

        assert_eq!(managed_information.expedited_bundles_sourced, Cumulative { bundles: 2, bytes: 15 });
        assert_eq!(managed_information.bulk_bundles_sourced, Cumulative { bundles: 1, bytes: 1 });
        assert_eq!(managed_information.normal_bundles_sourced, Cumulative::default());
    }

    #[test]
    fn records_deletions_by_reason_code() {
        let mut managed_information = ManagedInformation::default();

        managed_information.record_deletion(StatusReportReasonCode::LifetimeExpired, 10);
        managed_information.record_deletion(StatusReportReasonCode::TransmissionCanceled, 5);

        assert_eq!(managed_information.expired_deletions, 1);
        assert_eq!(managed_information.cancellation_deletions, 1);
        assert_eq!(managed_information.bytes_deleted, 15);
    }
}
