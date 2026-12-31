use core::time::Duration;

use crate::function::management_information_base::DefaultFaultHandlers;
use crate::function::management_information_base::DispositionOfIncompleteReceivedFile;
use crate::function::management_information_base::LocalEntityConfigurationInformation;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::management_information_base::RemoteEntityConfigurationInformation;
use crate::function::transaction::receiving_transaction::ReceivingTransactionState;
use crate::function::transaction::sending_transaction::SendingTransactionState;
use crate::function::transaction::sending_transaction::SourceFile;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::VERSION;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
use crate::service::cfdp_service::TransactionIdentifier;

#[derive(Debug, Clone, Copy)]
pub(crate) struct TestManagementInformationBase {
    pub local: LocalEntityConfigurationInformation,
    pub remote: RemoteEntityConfigurationInformation<u16>,
}

impl TestManagementInformationBase {
    pub(crate) fn new(local_entity_identifier: u64) -> Self {
        Self {
            local: LocalEntityConfigurationInformation {
                local_entity_identifier,
                end_of_file_sent_indication_required: true,
                end_of_file_received_indication_required: true,
                file_segment_received_indication_required: true,
                transaction_finished_indication_required_when_acting_as_receiving_entity: true,
                suspended_indication_required_when_acting_as_receiving_entity: true,
                resumed_indication_required_when_acting_as_receiving_entity: true,
                default_fault_handlers: DefaultFaultHandlers::new(HandlerCode::IssueNoticeOfCancellation).unwrap(),
            },
            remote: RemoteEntityConfigurationInformation {
                remote_entity_identifier: 0,
                protocol_version_number: VERSION,
                unitdata_transfer_address: 0,
                positive_acknowledgment_timer_interval: Some(Duration::from_secs(10)),
                negative_acknowledgment_timer_interval: Some(Duration::from_secs(10)),
                keep_alive_interval: None,
                immediate_negative_acknowledgment_mode_enabled: false,
                default_transmission_mode: TransmissionMode::Acknowledged,
                transaction_closure_requested: ClosureRequested::NotRequested,
                check_limit: 2,
                default_type_of_checksum: 0,
                disposition_of_incomplete_received_file: DispositionOfIncompleteReceivedFile::Discard,
                cyclic_redundancy_checks_required_on_transmission: true,
                maximum_file_segment_length: 8,
                keep_alive_discrepancy_limit: None,
                positive_acknowledgment_timer_expiration_limit: 2,
                negative_acknowledgment_timer_expiration_limit: 2,
                transaction_inactivity_limit: Duration::from_secs(1000),
            },
        }
    }
}

impl ManagementInformationBase for TestManagementInformationBase {
    type Address = u16;

    fn local_entity_configuration_information(&self) -> LocalEntityConfigurationInformation {
        self.local
    }

    fn remote_entity_configuration_information(&self, remote_entity_identifier: u64) -> Option<RemoteEntityConfigurationInformation<Self::Address>> {
        if remote_entity_identifier == 0 || remote_entity_identifier > 3 {
            return None;
        }

        Some(RemoteEntityConfigurationInformation {
            remote_entity_identifier,
            unitdata_transfer_address: 1000 + remote_entity_identifier as u16,
            ..self.remote
        })
    }

    fn check_timer_interval(&self, _remote_entity_identifier: u64) -> Duration {
        Duration::from_secs(10)
    }
}

pub(crate) fn sending_transaction_state(transmission_mode: TransmissionMode) -> SendingTransactionState {
    SendingTransactionState {
        transaction_identifier: TransactionIdentifier::new(1, 1),
        destination_entity_identifier: 2,
        transmission_mode,
        segmentation_control: SegmentationControl::RecordBoundariesNotPreserved,
        closure_requested: ClosureRequested::NotRequested,
        checksum_type: 0,
        source_file: SourceFile::Absent,
        large_file_flag: LargeFileFlag::SmallFile,
        file_size: Some(0),
        metadata_pending: false,
        progress: 0,
        file_data_sent: true,
        outstanding_read: None,
        file_checksum: 0,
        end_of_file_condition_code: None,
        end_of_file_pending: false,
        canceled: false,
        suspended: false,
        frozen: false,
        positive_acknowledgment: None,
        check_timer: None,
        inactivity_timer: None,
        finished_acknowledgment: None,
        prompt: None,
        closing: false,
    }
}

pub(crate) fn receiving_transaction_state(transmission_mode: TransmissionMode) -> ReceivingTransactionState {
    ReceivingTransactionState::new(TransactionIdentifier::new(1, 1), transmission_mode, LargeFileFlag::SmallFile, false)
}
