use crate::function::store_and_forward_overlay::INTERMEDIATE_DESTINATION_FILE_NAME_EXTENSION;
use crate::function::store_and_forward_overlay::StoreAndForwardOverlayError;
use crate::function::user_operation::user_operation_message::StoreAndForwardOverlayRequestParameter;
use crate::function::user_operation::user_operation_message::UserOperationMessage;
use crate::function::user_operation::user_operation_storage::UserOperationStorage;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::TraceControlFlag;
use crate::service::cfdp_service::put_request::PutRequest;

const SOURCE_ENTITY_IDENTIFIER_MAXIMUM_LENGTH: usize = 20;

/// CCSDS 727.0-B-5 - B2.4 Initiating an SFO Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransmissionInitiationProcedure<'l> {
    pub trace_control_flag: TraceControlFlag,
    pub closure_request: ClosureRequested,
    pub request_label: &'l [u8],
}

impl<'l> TransmissionInitiationProcedure<'l> {
    /// CCSDS 727.0-B-5 - B2.4.2 SFO Request
    pub fn new(trace_control_flag: TraceControlFlag, closure_request: ClosureRequested, request_label: &'l [u8]) -> Result<Self, StoreAndForwardOverlayError> {
        if !request_label.iter().all(|octet| (0x20..=0x7E).contains(octet)) {
            return Err(StoreAndForwardOverlayError::InvalidRequestLabel);
        }

        Ok(Self {
            trace_control_flag,
            closure_request,
            request_label,
        })
    }

    /// CCSDS 727.0-B-5 - B2.4.1 General
    pub fn initiate<'a>(&self, route: &[u64], put_request: &PutRequest<'a>, intermediate_destination_file_name: &'a mut [u8], mut storage: UserOperationStorage<'a>) -> Result<PutRequest<'a>, StoreAndForwardOverlayError> {
        let (source_entity_identifier, first_waypoint) = match route {
            [] => return Err(StoreAndForwardOverlayError::NoRoute),
            [_] => return Err(StoreAndForwardOverlayError::LocalDestination),
            [_, _] => return Ok(*put_request),
            [source_entity_identifier, first_waypoint, ..] => (*source_entity_identifier, *first_waypoint),
        };

        let transmission_mode = match put_request.transmission_mode {
            Some(transmission_mode) => transmission_mode,
            None => return Err(StoreAndForwardOverlayError::MissingTransmissionMode),
        };

        let request = UserOperationMessage::StoreAndForwardOverlayRequest(StoreAndForwardOverlayRequestParameter {
            trace_control_flag: self.trace_control_flag,
            transmission_mode,
            segmentation_control: put_request.segmentation_control.unwrap_or(SegmentationControl::RecordBoundariesNotPreserved),
            closure_request: self.closure_request,
            prior_waypoints_count: 0,
            request_label: self.request_label,
            source_entity_identifier,
            destination_entity_identifier: put_request.destination_entity_identifier,
            source_file_name: put_request.source_file_name,
            destination_file_name: put_request.destination_file_name,
        });

        if let Err(user_operation_error) = storage.push_message(&request) {
            return Err(StoreAndForwardOverlayError::UserOperationError(user_operation_error));
        }

        let messages_to_user = put_request.messages_to_user.iter().map(|message_to_user| UserOperationMessage::StoreAndForwardOverlayMessageToUser(message_to_user));
        let filestore_requests = put_request.filestore_requests.iter().map(|filestore_request| UserOperationMessage::StoreAndForwardOverlayFilestoreRequest(*filestore_request));
        let fault_handler_overrides = put_request.fault_handler_overrides.iter().map(|fault_handler_override| UserOperationMessage::StoreAndForwardOverlayFaultHandlerOverride(*fault_handler_override));
        let flow_label = put_request.flow_label.map(UserOperationMessage::StoreAndForwardOverlayFlowLabel);

        for user_operation_message in messages_to_user.chain(filestore_requests).chain(fault_handler_overrides).chain(flow_label) {
            if let Err(user_operation_error) = storage.push_message(&user_operation_message) {
                return Err(StoreAndForwardOverlayError::UserOperationError(user_operation_error));
            }
        }

        let destination_file_name = match put_request.source_file_name {
            Some(_) => match intermediate_file_name(source_entity_identifier, self.request_label, intermediate_destination_file_name) {
                Some(destination_file_name) => Some(destination_file_name),
                None => return Err(StoreAndForwardOverlayError::FileNameTooLong),
            },
            None => None,
        };

        match PutRequest::new(first_waypoint, put_request.source_file_name, destination_file_name, None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]) {
            Ok(put_request) => Ok(put_request),
            Err(cfdp_service_error) => Err(StoreAndForwardOverlayError::CfdpServiceError(cfdp_service_error)),
        }
    }
}

/// CCSDS 727.0-B-5 - B2.4.1 General
pub(crate) fn intermediate_file_name<'b>(source_entity_identifier: u64, request_label: &[u8], buffer: &'b mut [u8]) -> Option<&'b [u8]> {
    let mut digits = [0u8; SOURCE_ENTITY_IDENTIFIER_MAXIMUM_LENGTH];
    let mut digits_start = digits.len();
    let mut remainder = source_entity_identifier;

    loop {
        digits_start -= 1;
        digits[digits_start] = b'0' + (remainder % 10) as u8;
        remainder /= 10;

        if remainder == 0 {
            break;
        }
    }

    let mut part_start = 0;

    for part in [&digits[digits_start..], b"_", request_label, INTERMEDIATE_DESTINATION_FILE_NAME_EXTENSION] {
        let part_end = part_start + part.len();

        match buffer.get_mut(part_start..part_end) {
            Some(part_buffer) => part_buffer.copy_from_slice(part),
            None => return None,
        }

        part_start = part_end;
    }

    Some(&buffer[..part_start])
}

#[cfg(test)]
mod test {
    use crate::function::store_and_forward_overlay::StoreAndForwardOverlayError;
    use crate::function::store_and_forward_overlay::transmission_initiation_procedure::TransmissionInitiationProcedure;
    use crate::function::store_and_forward_overlay::transmission_initiation_procedure::intermediate_file_name;
    use crate::function::user_operation::test_support::storage;
    use crate::function::user_operation::user_operation_message::StoreAndForwardOverlayRequestParameter;
    use crate::function::user_operation::user_operation_message::UserOperationMessage;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::TraceControlFlag;
    use crate::service::cfdp_service::put_request::PutRequest;

    fn put_request(transmission_mode: Option<TransmissionMode>) -> PutRequest<'static> {
        PutRequest::new(9, Some(b"source"), Some(b"destination"), None, &[], Some(&[7]), transmission_mode, None, &[&[1]], &[]).unwrap()
    }

    fn procedure() -> TransmissionInitiationProcedure<'static> {
        TransmissionInitiationProcedure::new(TraceControlFlag::NoTraceRequested, ClosureRequested::Requested, b"label").unwrap()
    }

    #[test]
    fn requests_delivery_to_the_first_waypoint() {
        let mut file_name = [0u8; 32];

        storage!(storage);

        let initiated = procedure().initiate(&[1, 4, 5, 9], &put_request(Some(TransmissionMode::Unacknowledged)), &mut file_name, storage).unwrap();

        assert_eq!(initiated.destination_entity_identifier, 4);
        assert_eq!(initiated.source_file_name, Some(&b"source"[..]));
        assert_eq!(initiated.destination_file_name, Some(&b"1_label.sfo"[..]));
        assert_eq!(initiated.messages_to_user.len(), 3);
        assert_eq!(
            UserOperationMessage::read(initiated.messages_to_user[0]),
            Some(UserOperationMessage::StoreAndForwardOverlayRequest(StoreAndForwardOverlayRequestParameter {
                trace_control_flag: TraceControlFlag::NoTraceRequested,
                transmission_mode: TransmissionMode::Unacknowledged,
                segmentation_control: SegmentationControl::RecordBoundariesNotPreserved,
                closure_request: ClosureRequested::Requested,
                prior_waypoints_count: 0,
                request_label: b"label",
                source_entity_identifier: 1,
                destination_entity_identifier: 9,
                source_file_name: Some(b"source"),
                destination_file_name: Some(b"destination"),
            }))
        );
        assert_eq!(UserOperationMessage::read(initiated.messages_to_user[1]), Some(UserOperationMessage::StoreAndForwardOverlayMessageToUser(&[1])));
        assert_eq!(UserOperationMessage::read(initiated.messages_to_user[2]), Some(UserOperationMessage::StoreAndForwardOverlayFlowLabel(&[7])));
    }

    #[test]
    fn delivers_directly_without_a_waypoint() {
        let put_request = put_request(None);

        storage!(storage);

        assert_eq!(procedure().initiate(&[1, 9], &put_request, &mut [], storage), Ok(put_request));
    }

    #[test]
    fn rejects_requests_that_cannot_be_initiated() {
        for (route, transmission_mode, expected) in [
            (&[][..], None, StoreAndForwardOverlayError::NoRoute),
            (&[1][..], None, StoreAndForwardOverlayError::LocalDestination),
            (&[1, 4, 9][..], None, StoreAndForwardOverlayError::MissingTransmissionMode),
            (&[1, 4, 9][..], Some(TransmissionMode::Acknowledged), StoreAndForwardOverlayError::FileNameTooLong),
        ] {
            storage!(storage);

            assert_eq!(procedure().initiate(route, &put_request(transmission_mode), &mut [0; 10], storage), Err(expected));
        }

        assert_eq!(TransmissionInitiationProcedure::new(TraceControlFlag::NoTraceRequested, ClosureRequested::Requested, &[7]), Err(StoreAndForwardOverlayError::InvalidRequestLabel));
    }

    #[test]
    fn omits_leading_zeroes_of_the_source_entity_identifier() {
        assert_eq!(intermediate_file_name(0, b"a", &mut [0; 32]), Some(&b"0_a.sfo"[..]));
        assert_eq!(intermediate_file_name(1050, b"a", &mut [0; 32]), Some(&b"1050_a.sfo"[..]));
        assert_eq!(intermediate_file_name(u64::MAX, b"", &mut [0; 32]), Some(&b"18446744073709551615_.sfo"[..]));
    }
}
