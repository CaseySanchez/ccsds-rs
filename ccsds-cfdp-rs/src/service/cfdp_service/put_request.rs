pub use crate::service::cfdp_service::CfdpServiceError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
use crate::service::cfdp_service::FaultHandlerOverrideParameter;
use crate::service::cfdp_service::FilestoreRequestParameter;

const LENGTH_VALUE_MAXIMUM: usize = u8::MAX as usize;

/// CCSDS 727.0-B-5 - 3.4.1.2 Put.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PutRequest<'a> {
    pub destination_entity_identifier: u64,
    pub source_file_name: Option<&'a [u8]>,
    pub destination_file_name: Option<&'a [u8]>,
    pub segmentation_control: Option<SegmentationControl>,
    pub fault_handler_overrides: &'a [FaultHandlerOverrideParameter],
    pub flow_label: Option<&'a [u8]>,
    pub transmission_mode: Option<TransmissionMode>,
    pub closure_requested: Option<ClosureRequested>,
    pub messages_to_user: &'a [&'a [u8]],
    pub filestore_requests: &'a [FilestoreRequestParameter<'a>],
}

impl<'a> PutRequest<'a> {
    /// CCSDS 727.0-B-5 - 3.4.1.2 Put.request
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        destination_entity_identifier: u64,
        source_file_name: Option<&'a [u8]>,
        destination_file_name: Option<&'a [u8]>,
        segmentation_control: Option<SegmentationControl>,
        fault_handler_overrides: &'a [FaultHandlerOverrideParameter],
        flow_label: Option<&'a [u8]>,
        transmission_mode: Option<TransmissionMode>,
        closure_requested: Option<ClosureRequested>,
        messages_to_user: &'a [&'a [u8]],
        filestore_requests: &'a [FilestoreRequestParameter<'a>],
    ) -> Result<Self, CfdpServiceError> {
        if source_file_name.is_some() != destination_file_name.is_some() {
            return Err(CfdpServiceError::MissingFileName);
        }

        if [source_file_name, destination_file_name].into_iter().flatten().any(|file_name| file_name.is_empty() || file_name.len() > LENGTH_VALUE_MAXIMUM) {
            return Err(CfdpServiceError::InvalidFileNameLength);
        }

        if source_file_name.is_none() && segmentation_control.is_some() {
            return Err(CfdpServiceError::UnexpectedSegmentationControl);
        }

        for fault_handler_override in fault_handler_overrides {
            if !fault_handler_override.condition_code.is_fault() {
                return Err(CfdpServiceError::InvalidConditionCode);
            }

            if let HandlerCode::Reserved(_) = fault_handler_override.handler_code {
                return Err(CfdpServiceError::InvalidHandlerCode);
            }
        }

        if flow_label.is_some_and(|flow_label| flow_label.len() > LENGTH_VALUE_MAXIMUM) {
            return Err(CfdpServiceError::InvalidFlowLabelLength);
        }

        if messages_to_user.iter().any(|message_to_user| message_to_user.len() > LENGTH_VALUE_MAXIMUM) {
            return Err(CfdpServiceError::InvalidMessageToUserLength);
        }

        for filestore_request in filestore_requests {
            if filestore_request.action_code.second_file_name_present() && filestore_request.second_file_name.is_none() {
                return Err(CfdpServiceError::MissingSecondFileName);
            }

            if !filestore_request.action_code.second_file_name_present() && filestore_request.second_file_name.is_some() {
                return Err(CfdpServiceError::UnexpectedSecondFileName);
            }
        }

        Ok(Self {
            destination_entity_identifier,
            source_file_name,
            destination_file_name,
            segmentation_control,
            fault_handler_overrides,
            flow_label,
            transmission_mode,
            closure_requested,
            messages_to_user,
            filestore_requests,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
    use crate::service::cfdp_service::CfdpServiceError;
    use crate::service::cfdp_service::FaultHandlerOverrideParameter;
    use crate::service::cfdp_service::FilestoreRequestParameter;
    use crate::service::cfdp_service::put_request::PutRequest;

    fn put_request<'a>(source_file_name: Option<&'a [u8]>, destination_file_name: Option<&'a [u8]>, segmentation_control: Option<SegmentationControl>, fault_handler_overrides: &'a [FaultHandlerOverrideParameter], filestore_requests: &'a [FilestoreRequestParameter<'a>]) -> Result<PutRequest<'a>, CfdpServiceError> {
        PutRequest::new(2, source_file_name, destination_file_name, segmentation_control, fault_handler_overrides, None, None, None, &[], filestore_requests)
    }

    #[test]
    fn accepts_file_and_metadata_only() {
        assert!(put_request(Some(b"a"), Some(b"b"), Some(SegmentationControl::RecordBoundariesPreserved), &[], &[]).is_ok());
        assert!(put_request(None, None, None, &[], &[]).is_ok());
    }

    #[test]
    fn rejects_invalid_file_names() {
        assert_eq!(put_request(Some(b"a"), None, None, &[], &[]), Err(CfdpServiceError::MissingFileName));
        assert_eq!(put_request(Some(b""), Some(b"b"), None, &[], &[]), Err(CfdpServiceError::InvalidFileNameLength));
        assert_eq!(put_request(Some(&[0; 256]), Some(b"b"), None, &[], &[]), Err(CfdpServiceError::InvalidFileNameLength));
        assert_eq!(put_request(None, None, Some(SegmentationControl::RecordBoundariesNotPreserved), &[], &[]), Err(CfdpServiceError::UnexpectedSegmentationControl));
    }

    #[test]
    fn rejects_invalid_fault_handler_overrides() {
        let no_fault = [FaultHandlerOverrideParameter {
            condition_code: ConditionCode::NoError,
            handler_code: HandlerCode::IgnoreError,
        }];
        let reserved = [FaultHandlerOverrideParameter {
            condition_code: ConditionCode::NakLimitReached,
            handler_code: HandlerCode::Reserved(0),
        }];

        assert_eq!(put_request(None, None, None, &no_fault, &[]), Err(CfdpServiceError::InvalidConditionCode));
        assert_eq!(put_request(None, None, None, &reserved, &[]), Err(CfdpServiceError::InvalidHandlerCode));
    }

    #[test]
    fn rejects_invalid_filestore_requests() {
        let missing = [FilestoreRequestParameter {
            action_code: ActionCode::RenameFile,
            first_file_name: b"a",
            second_file_name: None,
        }];
        let unexpected = [FilestoreRequestParameter {
            action_code: ActionCode::DeleteFile,
            first_file_name: b"a",
            second_file_name: Some(b"b"),
        }];

        assert_eq!(put_request(None, None, None, &[], &missing), Err(CfdpServiceError::MissingSecondFileName));
        assert_eq!(put_request(None, None, None, &[], &unexpected), Err(CfdpServiceError::UnexpectedSecondFileName));
    }

    #[test]
    fn rejects_oversized_flow_label_and_message_to_user() {
        assert_eq!(PutRequest::new(2, None, None, None, &[], Some(&[0; 256]), None, None, &[], &[]), Err(CfdpServiceError::InvalidFlowLabelLength));
        assert_eq!(PutRequest::new(2, None, None, None, &[], None, None, None, &[&[0; 256]], &[]), Err(CfdpServiceError::InvalidMessageToUserLength));
    }
}
