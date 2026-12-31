use crate::function::store_and_forward_overlay::FinalDeliveryResult;
use crate::function::store_and_forward_overlay::StoreAndForwardOverlayError;
use crate::function::user_operation::user_operation_message::StoreAndForwardOverlayReportParameter;
use crate::function::user_operation::user_operation_message::StoreAndForwardOverlayRequestParameter;
use crate::function::user_operation::user_operation_message::UserOperationMessage;
use crate::function::user_operation::user_operation_message::UserOperationMessages;
use crate::function::user_operation::user_operation_storage::UserOperationStorage;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportCode;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportDirection;
use crate::service::cfdp_service::filestore_responses::FilestoreResponses;
use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
use crate::service::cfdp_service::put_request::PutRequest;
use crate::service::cfdp_service::transaction_finished_indication::TransactionFinishedIndication;

/// CCSDS 727.0-B-5 - B2.6 SFO Reporting
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportingProcedure {
    pub reporting_entity_identifier: u64,
}

impl ReportingProcedure {
    /// CCSDS 727.0-B-5 - B2.6 SFO Reporting
    pub fn new(reporting_entity_identifier: u64) -> Self {
        Self { reporting_entity_identifier }
    }

    /// CCSDS 727.0-B-5 - B2.6.1 General
    pub fn report<'a>(&self, request: &StoreAndForwardOverlayRequestParameter<'_>, report_code: ReportCode, direction: ReportDirection, route: &[u64], storage: UserOperationStorage<'a>) -> Result<Option<PutRequest<'a>>, StoreAndForwardOverlayError> {
        // The document leaves the three fields undefined for these report codes.
        let final_delivery_result = FinalDeliveryResult {
            condition_code: ConditionCode::NoError,
            delivery_code: DeliveryCode::DataComplete,
            file_status: FileStatus::DiscardedDeliberately,
        };

        self.submit(request, report_code, direction, final_delivery_result, None, route, storage)
    }

    /// CCSDS 727.0-B-5 - B2.6.1 General
    pub fn report_final_delivery<'a>(&self, request: &StoreAndForwardOverlayRequestParameter<'_>, transaction_finished_indication: &TransactionFinishedIndication<'_>, route: &[u64], storage: UserOperationStorage<'a>) -> Result<Option<PutRequest<'a>>, StoreAndForwardOverlayError> {
        let report_code = match transaction_finished_indication.condition_code {
            ConditionCode::NoError => ReportCode::FinalFileDeliveryTransactionCompleted,
            _ => ReportCode::FinalFileDeliveryTransactionFailed,
        };

        let final_delivery_result = FinalDeliveryResult {
            condition_code: transaction_finished_indication.condition_code,
            delivery_code: transaction_finished_indication.delivery_code,
            file_status: transaction_finished_indication.file_status,
        };

        self.submit(request, report_code, ReportDirection::TowardSource, final_delivery_result, transaction_finished_indication.filestore_responses, route, storage)
    }

    /// CCSDS 727.0-B-5 - B2.6.2 SFO Report
    #[allow(clippy::too_many_arguments)]
    fn submit<'a>(
        &self,
        request: &StoreAndForwardOverlayRequestParameter<'_>,
        report_code: ReportCode,
        direction: ReportDirection,
        final_delivery_result: FinalDeliveryResult,
        filestore_responses: Option<FilestoreResponses<'_>>,
        route: &[u64],
        mut storage: UserOperationStorage<'a>,
    ) -> Result<Option<PutRequest<'a>>, StoreAndForwardOverlayError> {
        let next_entity_identifier = match route {
            [_, next_entity_identifier, ..] => *next_entity_identifier,
            _ => return Ok(None),
        };

        let report = UserOperationMessage::StoreAndForwardOverlayReport(StoreAndForwardOverlayReportParameter {
            request_label: request.request_label,
            source_entity_identifier: request.source_entity_identifier,
            destination_entity_identifier: request.destination_entity_identifier,
            reporting_entity_identifier: self.reporting_entity_identifier,
            prior_waypoints_count: 0,
            prior_waypoints_count_of_request: request.prior_waypoints_count,
            report_code,
            condition_code: final_delivery_result.condition_code,
            direction,
            delivery_code: final_delivery_result.delivery_code,
            file_status: final_delivery_result.file_status,
        });

        if let Err(user_operation_error) = storage.push_message(&report) {
            return Err(StoreAndForwardOverlayError::UserOperationError(user_operation_error));
        }

        for filestore_response in filestore_responses.into_iter().flatten() {
            if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::StoreAndForwardOverlayFilestoreResponse(filestore_response.buffer())) {
                return Err(StoreAndForwardOverlayError::UserOperationError(user_operation_error));
            }
        }

        transmit(next_entity_identifier, storage)
    }

    /// CCSDS 727.0-B-5 - B2.7 Relaying an SFO Transmission Report
    pub fn received_report<'a>(&self, metadata_received_indication: &MetadataReceivedIndication<'a>) -> Option<StoreAndForwardOverlayReportParameter<'a>> {
        UserOperationMessages::new(metadata_received_indication.messages_to_user).find_map(|user_operation_message| match user_operation_message {
            UserOperationMessage::StoreAndForwardOverlayReport(report) => Some(report),
            _ => None,
        })
    }

    /// CCSDS 727.0-B-5 - B2.7 Relaying an SFO Transmission Report
    pub fn relay<'a>(&self, metadata_received_indication: &MetadataReceivedIndication<'_>, route: &[u64], mut storage: UserOperationStorage<'a>) -> Result<Option<PutRequest<'a>>, StoreAndForwardOverlayError> {
        let report = match self.received_report(metadata_received_indication) {
            Some(report) => report,
            None => return Ok(None),
        };

        let next_entity_identifier = match route {
            [_, next_entity_identifier, ..] => *next_entity_identifier,
            _ => return Ok(None),
        };

        let prior_waypoints_count = match report.prior_waypoints_count.checked_add(1) {
            Some(prior_waypoints_count) => prior_waypoints_count,
            None => return Ok(None),
        };

        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::StoreAndForwardOverlayReport(StoreAndForwardOverlayReportParameter { prior_waypoints_count, ..report })) {
            return Err(StoreAndForwardOverlayError::UserOperationError(user_operation_error));
        }

        for user_operation_message in UserOperationMessages::new(metadata_received_indication.messages_to_user) {
            if let UserOperationMessage::StoreAndForwardOverlayFilestoreResponse(_) = user_operation_message
                && let Err(user_operation_error) = storage.push_message(&user_operation_message)
            {
                return Err(StoreAndForwardOverlayError::UserOperationError(user_operation_error));
            }
        }

        transmit(next_entity_identifier, storage)
    }
}

/// CCSDS 727.0-B-5 - B2.6.1 General
fn transmit(next_entity_identifier: u64, storage: UserOperationStorage<'_>) -> Result<Option<PutRequest<'_>>, StoreAndForwardOverlayError> {
    match PutRequest::new(next_entity_identifier, None, None, None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]) {
        Ok(put_request) => Ok(Some(put_request)),
        Err(cfdp_service_error) => Err(StoreAndForwardOverlayError::CfdpServiceError(cfdp_service_error)),
    }
}

#[cfg(test)]
mod test {
    use crate::function::store_and_forward_overlay::reporting_procedure::ReportingProcedure;
    use crate::function::user_operation::test_support::conveyed;
    use crate::function::user_operation::test_support::storage;
    use crate::function::user_operation::user_operation_message::StoreAndForwardOverlayReportParameter;
    use crate::function::user_operation::user_operation_message::StoreAndForwardOverlayRequestParameter;
    use crate::function::user_operation::user_operation_message::UserOperationMessage;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportCode;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportDirection;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::TraceControlFlag;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::filestore_responses::FilestoreResponses;
    use crate::service::cfdp_service::messages_to_user::MessagesToUser;
    use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
    use crate::service::cfdp_service::put_request::PutRequest;
    use crate::service::cfdp_service::transaction_finished_indication::TransactionFinishedIndication;

    const TRANSACTION_IDENTIFIER: TransactionIdentifier = TransactionIdentifier {
        source_entity_identifier: 5,
        transaction_sequence_number: 2,
    };
    const REQUEST: StoreAndForwardOverlayRequestParameter<'static> = StoreAndForwardOverlayRequestParameter {
        trace_control_flag: TraceControlFlag::NoTraceRequested,
        transmission_mode: TransmissionMode::Acknowledged,
        segmentation_control: SegmentationControl::RecordBoundariesNotPreserved,
        closure_request: ClosureRequested::NotRequested,
        prior_waypoints_count: 2,
        request_label: b"label",
        source_entity_identifier: 1,
        destination_entity_identifier: 9,
        source_file_name: None,
        destination_file_name: None,
    };

    #[test]
    fn reports_final_delivery_and_relays_the_report() {
        for (condition_code, report_code) in [
            (ConditionCode::NoError, ReportCode::FinalFileDeliveryTransactionCompleted),
            (ConditionCode::InactivityDetected, ReportCode::FinalFileDeliveryTransactionFailed),
        ] {
            let transaction_finished_indication = TransactionFinishedIndication::new(TRANSACTION_IDENTIFIER, Some(FilestoreResponses::new(&[1, 4, 0x00, 1, 0x61, 0])), None, condition_code, FileStatus::Unreported, DeliveryCode::DataIncomplete);

            storage!(storage);

            let put_request = ReportingProcedure::new(5).report_final_delivery(&REQUEST, &transaction_finished_indication, &[5, 4, 1], storage).unwrap().unwrap();
            let report = StoreAndForwardOverlayReportParameter {
                request_label: b"label",
                source_entity_identifier: 1,
                destination_entity_identifier: 9,
                reporting_entity_identifier: 5,
                prior_waypoints_count: 0,
                prior_waypoints_count_of_request: 2,
                report_code,
                condition_code,
                direction: ReportDirection::TowardSource,
                delivery_code: DeliveryCode::DataIncomplete,
                file_status: FileStatus::Unreported,
            };

            assert_eq!(put_request.destination_entity_identifier, 4);
            assert_eq!(UserOperationMessage::read(put_request.messages_to_user[0]), Some(UserOperationMessage::StoreAndForwardOverlayReport(report)));
            assert_eq!(UserOperationMessage::read(put_request.messages_to_user[1]), Some(UserOperationMessage::StoreAndForwardOverlayFilestoreResponse(&[0x00, 1, 0x61, 0])));

            conveyed!(metadata_received_indication, put_request, TRANSACTION_IDENTIFIER);
            storage!(storage);

            let relayed = ReportingProcedure::new(4).relay(&metadata_received_indication, &[4, 1], storage).unwrap().unwrap();

            assert_eq!(relayed.destination_entity_identifier, 1);
            assert_eq!(UserOperationMessage::read(relayed.messages_to_user[0]), Some(UserOperationMessage::StoreAndForwardOverlayReport(StoreAndForwardOverlayReportParameter { prior_waypoints_count: 1, ..report })));
            assert_eq!(relayed.messages_to_user[1], put_request.messages_to_user[1]);

            storage!(storage);

            assert_eq!(ReportingProcedure::new(1).relay(&metadata_received_indication, &[1], storage), Ok(None));
        }
    }

    #[test]
    fn omits_reports_that_are_impossible_or_unnecessary() {
        for route in [&[][..], &[5]] {
            storage!(storage);

            assert_eq!(ReportingProcedure::new(5).report(&REQUEST, ReportCode::RoutingFailed, ReportDirection::TowardSource, route, storage), Ok(None));
        }

        storage!(storage);

        let put_request = ReportingProcedure::new(5).report(&REQUEST, ReportCode::RelayTransactionFailed, ReportDirection::TowardDestination, &[5, 9], storage).unwrap().unwrap();

        assert_eq!(put_request.destination_entity_identifier, 9);
        assert_eq!(put_request.messages_to_user.len(), 1);
    }

    #[test]
    fn stops_relaying_at_the_maximum_waypoints_count() {
        storage!(storage);

        let mut storage = storage;

        storage
            .push_message(&UserOperationMessage::StoreAndForwardOverlayReport(StoreAndForwardOverlayReportParameter {
                request_label: b"label",
                source_entity_identifier: 1,
                destination_entity_identifier: 9,
                reporting_entity_identifier: 5,
                prior_waypoints_count: 255,
                prior_waypoints_count_of_request: 0,
                report_code: ReportCode::RoutingFailed,
                condition_code: ConditionCode::NoError,
                direction: ReportDirection::TowardSource,
                delivery_code: DeliveryCode::DataComplete,
                file_status: FileStatus::DiscardedDeliberately,
            }))
            .unwrap();

        let put_request = PutRequest::new(4, None, None, None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]).unwrap();

        conveyed!(metadata_received_indication, put_request, TRANSACTION_IDENTIFIER);
        storage!(storage);

        assert_eq!(ReportingProcedure::new(4).relay(&metadata_received_indication, &[4, 1], storage), Ok(None));

        storage!(storage);

        assert_eq!(ReportingProcedure::new(4).relay(&MetadataReceivedIndication::new(TRANSACTION_IDENTIFIER, 5, None, None, None, MessagesToUser::new(&[])), &[4, 1], storage), Ok(None));
    }
}
