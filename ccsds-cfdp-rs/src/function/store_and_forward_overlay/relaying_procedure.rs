use crate::function::store_and_forward_overlay::Relaying;
use crate::function::store_and_forward_overlay::StoreAndForwardOverlayError;
use crate::function::store_and_forward_overlay::transmission_initiation_procedure::intermediate_file_name;
use crate::function::user_operation::user_operation_message::StoreAndForwardOverlayRequestParameter;
use crate::function::user_operation::user_operation_message::UserOperationMessage;
use crate::function::user_operation::user_operation_message::UserOperationMessages;
use crate::function::user_operation::user_operation_storage::UserOperationStorage;
use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportCode;
use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
use crate::service::cfdp_service::put_request::PutRequest;

const FILE_NAME_MAXIMUM_LENGTH: usize = 255;

/// CCSDS 727.0-B-5 - B2.5 Relaying an SFO Transmission File Data Unit
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RelayingProcedure;

impl RelayingProcedure {
    /// CCSDS 727.0-B-5 - B2.5 Relaying an SFO Transmission File Data Unit
    pub fn request<'a>(&self, metadata_received_indication: &MetadataReceivedIndication<'a>) -> Option<StoreAndForwardOverlayRequestParameter<'a>> {
        UserOperationMessages::new(metadata_received_indication.messages_to_user).find_map(|user_operation_message| match user_operation_message {
            UserOperationMessage::StoreAndForwardOverlayRequest(request) => Some(request),
            _ => None,
        })
    }

    /// CCSDS 727.0-B-5 - B2.5 Relaying an SFO Transmission File Data Unit
    pub fn relay<'a>(&self, metadata_received_indication: &MetadataReceivedIndication<'a>, route: &[u64], storage: UserOperationStorage<'a>) -> Result<Option<Relaying<'a>>, StoreAndForwardOverlayError> {
        let request = match self.request(metadata_received_indication) {
            Some(request) => request,
            None => return Ok(None),
        };

        let result = match route {
            [] => return Ok(Some(Relaying::Report(ReportCode::RoutingFailed))),
            [_] => return Ok(Some(Relaying::LocalDestination)),
            [_, _] => self.deliver(metadata_received_indication, &request, storage).map(Relaying::FinalDelivery),
            [_, first_waypoint, ..] => {
                let prior_waypoints_count = match request.prior_waypoints_count.checked_add(1) {
                    Some(prior_waypoints_count) => prior_waypoints_count,
                    None => return Ok(Some(Relaying::Report(ReportCode::MaximumNumberOfWaypointsExceeded))),
                };

                if let Some(destination_file_name) = metadata_received_indication.destination_file_name
                    && intermediate_file_name(request.source_entity_identifier, request.request_label, &mut [0; FILE_NAME_MAXIMUM_LENGTH]) != Some(destination_file_name)
                {
                    return Ok(Some(Relaying::Report(ReportCode::InvalidIntermediateDestinationFileName)));
                }

                self.forward(metadata_received_indication, *first_waypoint, prior_waypoints_count, storage).map(Relaying::Relay)
            },
        };

        result.map(Some)
    }

    /// CCSDS 727.0-B-5 - B2.5 Relaying an SFO Transmission File Data Unit
    fn forward<'a>(&self, metadata_received_indication: &MetadataReceivedIndication<'a>, first_waypoint: u64, prior_waypoints_count: u8, mut storage: UserOperationStorage<'a>) -> Result<PutRequest<'a>, StoreAndForwardOverlayError> {
        for user_operation_message in UserOperationMessages::new(metadata_received_indication.messages_to_user) {
            let relayed_message = match user_operation_message {
                UserOperationMessage::StoreAndForwardOverlayRequest(request) => UserOperationMessage::StoreAndForwardOverlayRequest(StoreAndForwardOverlayRequestParameter { prior_waypoints_count, ..request }),
                UserOperationMessage::StoreAndForwardOverlayFlowLabel(_) | UserOperationMessage::StoreAndForwardOverlayFaultHandlerOverride(_) | UserOperationMessage::StoreAndForwardOverlayMessageToUser(_) | UserOperationMessage::StoreAndForwardOverlayFilestoreRequest(_) => user_operation_message,
                _ => continue,
            };

            if let Err(user_operation_error) = storage.push_message(&relayed_message) {
                return Err(StoreAndForwardOverlayError::UserOperationError(user_operation_error));
            }
        }

        let file_name = metadata_received_indication.destination_file_name;

        match PutRequest::new(first_waypoint, file_name, file_name, None, &[], None, None, None, storage.into_parameters().messages_to_user, &[]) {
            Ok(put_request) => Ok(put_request),
            Err(cfdp_service_error) => Err(StoreAndForwardOverlayError::CfdpServiceError(cfdp_service_error)),
        }
    }

    /// CCSDS 727.0-B-5 - B2.5 Relaying an SFO Transmission File Data Unit
    fn deliver<'a>(&self, metadata_received_indication: &MetadataReceivedIndication<'a>, request: &StoreAndForwardOverlayRequestParameter<'a>, mut storage: UserOperationStorage<'a>) -> Result<PutRequest<'a>, StoreAndForwardOverlayError> {
        let mut flow_label = None;

        for user_operation_message in UserOperationMessages::new(metadata_received_indication.messages_to_user) {
            let result = match user_operation_message {
                UserOperationMessage::StoreAndForwardOverlayFlowLabel(received_flow_label) => {
                    flow_label = Some(received_flow_label);

                    Ok(())
                },
                UserOperationMessage::StoreAndForwardOverlayFaultHandlerOverride(fault_handler_override) => storage.push_fault_handler_override(fault_handler_override),
                UserOperationMessage::StoreAndForwardOverlayMessageToUser(message_to_user) => storage.push_message_to_user(message_to_user),
                UserOperationMessage::StoreAndForwardOverlayFilestoreRequest(filestore_request) => storage.push_filestore_request(filestore_request),
                _ => Ok(()),
            };

            if let Err(user_operation_error) = result {
                return Err(StoreAndForwardOverlayError::UserOperationError(user_operation_error));
            }
        }

        if let Err(user_operation_error) = storage.push_message(&UserOperationMessage::StoreAndForwardOverlayRequest(*request)) {
            return Err(StoreAndForwardOverlayError::UserOperationError(user_operation_error));
        }

        let parameters = storage.into_parameters();

        match PutRequest::new(
            request.destination_entity_identifier,
            request.source_file_name,
            request.destination_file_name,
            request.source_file_name.map(|_| request.segmentation_control),
            parameters.fault_handler_overrides,
            flow_label,
            Some(request.transmission_mode),
            None,
            parameters.messages_to_user,
            parameters.filestore_requests,
        ) {
            Ok(put_request) => Ok(put_request),
            Err(cfdp_service_error) => Err(StoreAndForwardOverlayError::CfdpServiceError(cfdp_service_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::store_and_forward_overlay::Relaying;
    use crate::function::store_and_forward_overlay::relaying_procedure::RelayingProcedure;
    use crate::function::store_and_forward_overlay::transmission_initiation_procedure::TransmissionInitiationProcedure;
    use crate::function::user_operation::test_support::conveyed;
    use crate::function::user_operation::test_support::storage;
    use crate::function::user_operation::user_operation_message::StoreAndForwardOverlayRequestParameter;
    use crate::function::user_operation::user_operation_message::UserOperationMessage;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_report_fixed_fields::ReportCode;
    use crate::protocol_data_unit::reserved_cfdp_message::store_and_forward_overlay_request::TraceControlFlag;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
    use crate::protocol_data_unit::type_length_value_parameter::filestore_request::ActionCode;
    use crate::service::cfdp_service::FaultHandlerOverrideParameter;
    use crate::service::cfdp_service::FilestoreRequestParameter;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::messages_to_user::MessagesToUser;
    use crate::service::cfdp_service::metadata_received_indication::MetadataReceivedIndication;
    use crate::service::cfdp_service::put_request::PutRequest;

    const TRANSACTION_IDENTIFIER: TransactionIdentifier = TransactionIdentifier {
        source_entity_identifier: 1,
        transaction_sequence_number: 5,
    };

    fn desired() -> PutRequest<'static> {
        PutRequest::new(
            9,
            Some(b"source"),
            Some(b"destination"),
            Some(SegmentationControl::RecordBoundariesPreserved),
            &[FaultHandlerOverrideParameter {
                condition_code: ConditionCode::NakLimitReached,
                handler_code: HandlerCode::IgnoreError,
            }],
            Some(&[7]),
            Some(TransmissionMode::Acknowledged),
            None,
            &[&[1]],
            &[FilestoreRequestParameter {
                action_code: ActionCode::CreateFile,
                first_file_name: b"a",
                second_file_name: None,
            }],
        )
        .unwrap()
    }

    macro_rules! initiated {
        ($metadata_received_indication:ident) => {
            let mut file_name = [0u8; 32];

            storage!(storage);

            let put_request = TransmissionInitiationProcedure::new(TraceControlFlag::TraceInBothDirections, ClosureRequested::NotRequested, b"label").unwrap().initiate(&[1, 4, 5, 9], &desired(), &mut file_name, storage).unwrap();

            conveyed!($metadata_received_indication, put_request, TRANSACTION_IDENTIFIER);
        };
    }

    #[test]
    fn relays_to_the_next_waypoint_then_delivers() {
        initiated!(metadata_received_indication);
        storage!(storage);

        let put_request = match RelayingProcedure.relay(&metadata_received_indication, &[4, 5, 9], storage) {
            Ok(Some(Relaying::Relay(put_request))) => put_request,
            _ => panic!(),
        };

        assert_eq!(put_request.destination_entity_identifier, 5);
        assert_eq!(put_request.source_file_name, Some(&b"1_label.sfo"[..]));
        assert_eq!(put_request.destination_file_name, Some(&b"1_label.sfo"[..]));
        assert_eq!(put_request.messages_to_user.len(), 5);

        conveyed!(relayed, put_request, TransactionIdentifier::new(4, 1));

        let request = RelayingProcedure.request(&relayed).unwrap();

        assert_eq!(request.prior_waypoints_count, 1);

        storage!(storage);

        let put_request = match RelayingProcedure.relay(&relayed, &[5, 9], storage) {
            Ok(Some(Relaying::FinalDelivery(put_request))) => put_request,
            _ => panic!(),
        };
        let desired = desired();

        assert_eq!(put_request.messages_to_user[0], desired.messages_to_user[0]);
        assert_eq!(UserOperationMessage::read(put_request.messages_to_user[1]), Some(UserOperationMessage::StoreAndForwardOverlayRequest(request)));
        assert_eq!(PutRequest { messages_to_user: desired.messages_to_user, ..put_request }, desired);
    }

    #[test]
    fn stops_at_the_destination_and_without_a_route() {
        initiated!(metadata_received_indication);

        for (route, expected) in [(&[9][..], Relaying::LocalDestination), (&[][..], Relaying::Report(ReportCode::RoutingFailed))] {
            storage!(storage);

            assert_eq!(RelayingProcedure.relay(&metadata_received_indication, route, storage), Ok(Some(expected)));
        }

        storage!(storage);

        let unrelated = MetadataReceivedIndication::new(TRANSACTION_IDENTIFIER, 1, None, None, None, MessagesToUser::new(&[]));

        assert_eq!(RelayingProcedure.relay(&unrelated, &[4, 5, 9], storage), Ok(None));
    }

    #[test]
    fn reports_disallowed_relaying() {
        initiated!(metadata_received_indication);
        storage!(storage);

        let misnamed = MetadataReceivedIndication {
            destination_file_name: Some(b"other.sfo"),
            ..metadata_received_indication
        };

        assert_eq!(RelayingProcedure.relay(&misnamed, &[4, 5, 9], storage), Ok(Some(Relaying::Report(ReportCode::InvalidIntermediateDestinationFileName))));

        let request = RelayingProcedure.request(&metadata_received_indication).unwrap();

        storage!(exhausted);

        let mut exhausted = exhausted;

        exhausted.push_message(&UserOperationMessage::StoreAndForwardOverlayRequest(StoreAndForwardOverlayRequestParameter { prior_waypoints_count: 255, ..request })).unwrap();

        let parameters = exhausted.into_parameters();
        let put_request = PutRequest::new(4, None, None, None, &[], None, None, None, parameters.messages_to_user, &[]).unwrap();

        conveyed!(metadata_received_indication, put_request, TRANSACTION_IDENTIFIER);
        storage!(storage);

        assert_eq!(RelayingProcedure.relay(&metadata_received_indication, &[4, 5, 9], storage), Ok(Some(Relaying::Report(ReportCode::MaximumNumberOfWaypointsExceeded))));
    }
}
