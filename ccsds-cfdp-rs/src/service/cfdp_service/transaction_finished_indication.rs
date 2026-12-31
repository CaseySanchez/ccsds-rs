use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
use crate::service::cfdp_service::StatusReport;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::cfdp_service::filestore_responses::FilestoreResponses;

/// CCSDS 727.0-B-5 - 3.4.8.2 Transaction-Finished.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionFinishedIndication<'a> {
    pub transaction_identifier: TransactionIdentifier,
    pub filestore_responses: Option<FilestoreResponses<'a>>,
    pub status_report: Option<StatusReport>,
    pub condition_code: ConditionCode,
    pub file_status: FileStatus,
    pub delivery_code: DeliveryCode,
}

impl<'a> TransactionFinishedIndication<'a> {
    /// CCSDS 727.0-B-5 - 3.4.8.2 Transaction-Finished.indication
    pub fn new(transaction_identifier: TransactionIdentifier, filestore_responses: Option<FilestoreResponses<'a>>, status_report: Option<StatusReport>, condition_code: ConditionCode, file_status: FileStatus, delivery_code: DeliveryCode) -> Self {
        Self {
            transaction_identifier,
            filestore_responses,
            status_report,
            condition_code,
            file_status,
            delivery_code,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::DeliveryCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::transaction_finished_indication::TransactionFinishedIndication;

    #[test]
    fn holds_parameters() {
        let transaction_finished_indication = TransactionFinishedIndication::new(TransactionIdentifier::new(1, 2), None, None, ConditionCode::NakLimitReached, FileStatus::Unreported, DeliveryCode::DataComplete);

        assert_eq!(transaction_finished_indication.transaction_identifier, TransactionIdentifier::new(1, 2));
        assert_eq!(transaction_finished_indication.filestore_responses, None);
        assert_eq!(transaction_finished_indication.status_report, None);
        assert_eq!(transaction_finished_indication.condition_code, ConditionCode::NakLimitReached);
        assert_eq!(transaction_finished_indication.file_status, FileStatus::Unreported);
        assert_eq!(transaction_finished_indication.delivery_code, DeliveryCode::DataComplete);
    }
}
