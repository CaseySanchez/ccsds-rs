pub use crate::function::RemoteAmsOutbox;
pub use crate::function::assertion_replication_procedure::assertion_replication_procedure::AssertionReplicationProcedure;
pub use crate::function::assertion_reporting_procedure::assertion_reporting_procedure::AssertionReportingProcedure;
pub use crate::function::cancellation_replication_procedure::cancellation_replication_procedure::CancellationReplicationProcedure;
pub use crate::function::cancellation_reporting_procedure::cancellation_reporting_procedure::CancellationReportingProcedure;
pub use crate::function::declaration_procedure::declaration_procedure::DeclarationProcedure;
pub use crate::function::neighbor_forwarding_procedure::neighbor_forwarding_procedure::NeighborForwardingProcedure;
pub use crate::function::petition_procedure::petition_procedure::PetitionProcedure;
pub use crate::function::private_and_announced_message_forwarding_procedure::private_and_announced_message_forwarding_procedure::PrivateAndAnnouncedMessageForwardingProcedure;
pub use crate::function::published_message_forwarding_procedure::published_message_forwarding_procedure::PublishedMessageForwardingProcedure;
pub use crate::function::remote_ams_gateway_state::KnownNeighbor;
pub use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;
pub use crate::service::remote_ams_gateway::RemoteAmsGatewayError;

use crate::function::RemoteAmsProcedureError;
use crate::function::RemoteAmsRequest;
use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
use crate::function::module_state::NotedAssertion;
use crate::function::remote_ams_gateway_state::NotedModuleRole;
use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::pseudo_subject_number;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnit;
use crate::service::asynchronous_message_service::FLOW_LABEL_DEFAULT;
use crate::service::asynchronous_message_service::ServiceMode;
use crate::service::asynchronous_message_service::assert_invitation_indication::AssertInvitationIndication;
use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;
use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
use crate::service::asynchronous_message_service::cancel_invitation_indication::CancelInvitationIndication;
use crate::service::asynchronous_message_service::cancel_subscription_indication::CancelSubscriptionIndication;
use crate::service::asynchronous_message_service::cancel_subscription_request::CancelSubscriptionRequest;
use crate::service::asynchronous_message_service::message_indication::MessageIndication;
use crate::service::asynchronous_message_service::register_indication::RegisterIndication;
use crate::service::asynchronous_message_service::send_request::SendRequest;
use crate::service::asynchronous_message_service::unregister_indication::UnregisterIndication;
use crate::service::transport_service::transport_indication::TransportIndication;
use crate::service::transport_service::transport_request::TransportRequest;

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
pub struct RemoteAmsGateway<'s, ManagementInformationBase: RemoteAmsGatewayManagementInformationBase> {
    pub management_information_base: ManagementInformationBase,
    pub remote_ams_gateway_state: RemoteAmsGatewayState<'s, ManagementInformationBase::Neighbor>,
    pub service_mode: ServiceMode,
    pub declaration_procedure: DeclarationProcedure,
    pub petition_procedure: PetitionProcedure,
    pub assertion_reporting_procedure: AssertionReportingProcedure,
    pub cancellation_reporting_procedure: CancellationReportingProcedure,
    pub assertion_replication_procedure: AssertionReplicationProcedure,
    pub cancellation_replication_procedure: CancellationReplicationProcedure,
    pub private_and_announced_message_forwarding_procedure: PrivateAndAnnouncedMessageForwardingProcedure,
    pub published_message_forwarding_procedure: PublishedMessageForwardingProcedure,
    pub neighbor_forwarding_procedure: NeighborForwardingProcedure,
    pub outbox: RemoteAmsOutbox<'s, ManagementInformationBase::Neighbor>,
}

impl<'s, ManagementInformationBase: RemoteAmsGatewayManagementInformationBase> RemoteAmsGateway<'s, ManagementInformationBase> {
    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub fn new(management_information_base: ManagementInformationBase, remote_ams_gateway_state: RemoteAmsGatewayState<'s, ManagementInformationBase::Neighbor>, service_mode: ServiceMode, checksum_flag: bool, outbox: RemoteAmsOutbox<'s, ManagementInformationBase::Neighbor>) -> Self {
        Self {
            management_information_base,
            remote_ams_gateway_state,
            service_mode,
            declaration_procedure: DeclarationProcedure::new(),
            petition_procedure: PetitionProcedure::new(),
            assertion_reporting_procedure: AssertionReportingProcedure::new(),
            cancellation_reporting_procedure: CancellationReportingProcedure::new(),
            assertion_replication_procedure: AssertionReplicationProcedure::new(),
            cancellation_replication_procedure: CancellationReplicationProcedure::new(),
            private_and_announced_message_forwarding_procedure: PrivateAndAnnouncedMessageForwardingProcedure::new(),
            published_message_forwarding_procedure: PublishedMessageForwardingProcedure::new(checksum_flag),
            neighbor_forwarding_procedure: NeighborForwardingProcedure::new(),
            outbox,
        }
    }
}

impl<'s, ManagementInformationBase> RemoteAmsGateway<'s, ManagementInformationBase>
where
    ManagementInformationBase: RemoteAmsGatewayManagementInformationBase,
{
    /// CCSDS 735.1-B-1 - 4.4.2.1 Initial Declaration
    pub fn declare(&mut self) -> RemoteAmsGatewayOutputs<'_, 's, ManagementInformationBase::Neighbor, ManagementInformationBase::Error> {
        let result = self.declaration_procedure.declare(&self.management_information_base, &mut self.remote_ams_gateway_state, &mut self.outbox);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.1 Subsequent Declaration Activity
    pub fn insert_neighbor(&mut self, known_neighbor: KnownNeighbor<ManagementInformationBase::Neighbor>) -> RemoteAmsGatewayOutputs<'_, 's, ManagementInformationBase::Neighbor, ManagementInformationBase::Error> {
        let result = self.declaration_procedure.insert_neighbor(&self.management_information_base, &mut self.remote_ams_gateway_state, known_neighbor, &mut self.outbox);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.2 Subsequent Declaration Activity
    pub fn remove_neighbor(&mut self, neighbor: &ManagementInformationBase::Neighbor) -> RemoteAmsGatewayOutputs<'_, 's, ManagementInformationBase::Neighbor, ManagementInformationBase::Error> {
        let result = self.declaration_procedure.remove_neighbor(&self.management_information_base, &mut self.remote_ams_gateway_state, neighbor, &mut self.outbox);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.3 Subsequent Declaration Activity
    pub fn terminate(&mut self) -> RemoteAmsGatewayOutputs<'_, 's, ManagementInformationBase::Neighbor, ManagementInformationBase::Error> {
        let result = self.declaration_procedure.terminate(&self.management_information_base, &mut self.remote_ams_gateway_state, &mut self.outbox);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.4.1 Overview
    pub fn transport_indication(&mut self, transport_indication: TransportIndication<'_, ManagementInformationBase::Neighbor>) -> RemoteAmsGatewayOutputs<'_, 's, ManagementInformationBase::Neighbor, ManagementInformationBase::Error> {
        let remote_ams_protocol_data_unit = match RemoteAmsProtocolDataUnit::new(transport_indication.transport_service_data_unit) {
            Ok(remote_ams_protocol_data_unit) => remote_ams_protocol_data_unit,
            Err(_) => return self.outputs(None),
        };

        if remote_ams_protocol_data_unit.validate().is_err() {
            return self.outputs(None);
        }

        let neighbor = &transport_indication.source_transport_service_address;

        let result = match remote_ams_protocol_data_unit.envelope_header().control_code() {
            ControlCode::PetitionAssertion => self.assertion_replication_procedure.replicate(&self.management_information_base, &mut self.remote_ams_gateway_state, neighbor, &remote_ams_protocol_data_unit, &mut self.outbox),
            ControlCode::PetitionCancellation => self.cancellation_replication_procedure.replicate(&self.management_information_base, &mut self.remote_ams_gateway_state, neighbor, &remote_ams_protocol_data_unit, &mut self.outbox),
            ControlCode::PublishOnReception | ControlCode::SendOnReception | ControlCode::AnnounceOnReception => self.neighbor_forwarding_procedure.forward(&self.management_information_base, &self.remote_ams_gateway_state, neighbor, &remote_ams_protocol_data_unit, &mut self.outbox),
            ControlCode::Reserved(_) => Ok(()),
        };

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.4.8 Forwarding of Private and Announced Messages via RAMS
    pub fn message_indication<ApplicationData: AsRef<[u8]>>(&mut self, message_indication: MessageIndication<ApplicationData>) -> RemoteAmsGatewayOutputs<'_, 's, ManagementInformationBase::Neighbor, ManagementInformationBase::Error> {
        let result = if message_indication.subject_number < 0 {
            self.private_and_announced_message_forwarding_procedure.forward(&self.management_information_base, &self.remote_ams_gateway_state, &message_indication, &mut self.outbox)
        } else if message_indication.subject_number > 0 {
            self.published_message_forwarding_procedure.forward(&self.management_information_base, &self.remote_ams_gateway_state, &message_indication, &mut self.outbox)
        } else {
            Ok(())
        };

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.4.4 Assertion Reporting
    pub fn assert_subscription_indication(&mut self, assert_subscription_indication: AssertSubscriptionIndication) -> RemoteAmsGatewayOutputs<'_, 's, ManagementInformationBase::Neighbor, ManagementInformationBase::Error> {
        let result = self.assertion_reporting_procedure.report(&self.management_information_base, &mut self.remote_ams_gateway_state, &assert_subscription_indication, &mut self.outbox);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.4.5 Cancellation Reporting
    pub fn cancel_subscription_indication(&mut self, cancel_subscription_indication: CancelSubscriptionIndication) -> RemoteAmsGatewayOutputs<'_, 's, ManagementInformationBase::Neighbor, ManagementInformationBase::Error> {
        let result = self.cancellation_reporting_procedure.report(&self.management_information_base, &mut self.remote_ams_gateway_state, &cancel_subscription_indication, &mut self.outbox);

        self.conclude(result)
    }

    /// CCSDS 735.1-B-1 - 4.4.9.3 Forwarding of Published Messages via RAMS
    pub fn register_indication(&mut self, register_indication: RegisterIndication) -> Result<(), RemoteAmsGatewayError<ManagementInformationBase::Error>> {
        let noted_module_role = NotedModuleRole {
            unit_number: register_indication.unit_number_of_new_module,
            module_number: register_indication.module_number_of_new_module,
            role_number: register_indication.role_number_of_new_module,
        };

        match self.remote_ams_gateway_state.note_module(noted_module_role) {
            Ok(()) => Ok(()),
            Err(remote_ams_gateway_state_error) => Err(RemoteAmsGatewayError::RemoteAmsGatewayStateError(remote_ams_gateway_state_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.9.3 Forwarding of Published Messages via RAMS
    pub fn unregister_indication(&mut self, unregister_indication: UnregisterIndication) {
        self.remote_ams_gateway_state.forget_module(unregister_indication.unit_number_of_removed_module, unregister_indication.module_number_of_removed_module);
    }

    /// CCSDS 735.1-B-1 - 4.4.10.3.2 Forwarding from Neighbors
    pub fn assert_invitation_indication(&mut self, assert_invitation_indication: AssertInvitationIndication) -> Result<(), RemoteAmsGatewayError<ManagementInformationBase::Error>> {
        let noted_invitation = NotedAssertion {
            asserting_unit_number: assert_invitation_indication.unit_number_of_inviting_module,
            asserting_module_number: assert_invitation_indication.module_number_of_inviting_module,
            subject_number: assert_invitation_indication.subject_number,
            continuum_number: assert_invitation_indication.continuum_number_of_invitees,
            unit_number: assert_invitation_indication.unit_number_of_invitees,
            role_number: assert_invitation_indication.role_number_of_invitees,
            delivery_vector_number: self.management_information_base.delivery_vector_number(assert_invitation_indication.service_mode),
            priority: assert_invitation_indication.priority,
            flow_label: assert_invitation_indication.flow_label,
        };

        match self.remote_ams_gateway_state.note_invitation(noted_invitation) {
            Ok(()) => Ok(()),
            Err(remote_ams_gateway_state_error) => Err(RemoteAmsGatewayError::RemoteAmsGatewayStateError(remote_ams_gateway_state_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 4.4.10.3.2 Forwarding from Neighbors
    pub fn cancel_invitation_indication(&mut self, cancel_invitation_indication: CancelInvitationIndication) {
        let noted_invitation = NotedAssertion {
            asserting_unit_number: cancel_invitation_indication.unit_number_of_disinviting_module,
            asserting_module_number: cancel_invitation_indication.module_number_of_disinviting_module,
            subject_number: cancel_invitation_indication.subject_number,
            continuum_number: cancel_invitation_indication.continuum_number_of_invitees,
            unit_number: cancel_invitation_indication.unit_number_of_invitees,
            role_number: cancel_invitation_indication.role_number_of_invitees,
            delivery_vector_number: 0,
            priority: 0,
            flow_label: 0,
        };

        self.remote_ams_gateway_state.forget_invitation(&noted_invitation);
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    fn conclude(&mut self, result: Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>>) -> RemoteAmsGatewayOutputs<'_, 's, ManagementInformationBase::Neighbor, ManagementInformationBase::Error> {
        match result {
            Ok(()) => self.outputs(None),
            Err(remote_ams_procedure_error) => {
                self.outbox.clear();

                self.outputs(Some(RemoteAmsGatewayError::RemoteAmsProcedureError(remote_ams_procedure_error)))
            },
        }
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    fn outputs(&mut self, remote_ams_gateway_error: Option<RemoteAmsGatewayError<ManagementInformationBase::Error>>) -> RemoteAmsGatewayOutputs<'_, 's, ManagementInformationBase::Neighbor, ManagementInformationBase::Error> {
        RemoteAmsGatewayOutputs {
            local_continuum_number: self.management_information_base.local_continuum_number(),
            service_mode: self.service_mode,
            outbox: &mut self.outbox,
            remote_ams_gateway_error,
        }
    }
}

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteAmsGatewayOutput<'o, Neighbor> {
    TransportRequest(TransportRequest<'o, Neighbor>),
    AssertSubscriptionRequest(AssertSubscriptionRequest),
    CancelSubscriptionRequest(CancelSubscriptionRequest),
    SendRequest(SendRequest<&'o [u8]>),
}

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
#[must_use]
pub struct RemoteAmsGatewayOutputs<'g, 's, Neighbor, ManagementInformationBaseError> {
    local_continuum_number: u16,
    service_mode: ServiceMode,
    outbox: &'g mut RemoteAmsOutbox<'s, Neighbor>,
    remote_ams_gateway_error: Option<RemoteAmsGatewayError<ManagementInformationBaseError>>,
}

impl<'g, 's, Neighbor, ManagementInformationBaseError> RemoteAmsGatewayOutputs<'g, 's, Neighbor, ManagementInformationBaseError> {
    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub fn poll(&mut self) -> Result<Option<RemoteAmsGatewayOutput<'_, Neighbor>>, RemoteAmsGatewayError<ManagementInformationBaseError>> {
        if let Some(transmission) = self.outbox.take_transmission() {
            let transport_service_data_unit = self.outbox.message(transmission.start, transmission.end);

            return Ok(Some(RemoteAmsGatewayOutput::TransportRequest(TransportRequest::new(transport_service_data_unit, transmission.address, FLOW_LABEL_DEFAULT))));
        }

        match self.outbox.take_request() {
            Some(RemoteAmsRequest::AssertSubscription(subscription_specification)) => match AssertSubscriptionRequest::new(subscription_specification.subject_number, self.service_mode, None, None, subscription_specification.continuum_number, subscription_specification.unit_number, subscription_specification.role_number) {
                Ok(assert_subscription_request) => Ok(Some(RemoteAmsGatewayOutput::AssertSubscriptionRequest(assert_subscription_request))),
                Err(asynchronous_message_service_error) => Err(RemoteAmsGatewayError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
            },
            Some(RemoteAmsRequest::CancelSubscription(subscription_specification)) => match CancelSubscriptionRequest::new(subscription_specification.subject_number, subscription_specification.continuum_number, subscription_specification.unit_number, subscription_specification.role_number) {
                Ok(cancel_subscription_request) => Ok(Some(RemoteAmsGatewayOutput::CancelSubscriptionRequest(cancel_subscription_request))),
                Err(asynchronous_message_service_error) => Err(RemoteAmsGatewayError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
            },
            Some(RemoteAmsRequest::Send { unit_number, module_number, start, end }) => {
                let application_data = self.outbox.message(start, end);

                let application_data_length = match u16::try_from(application_data.len()) {
                    Ok(application_data_length) => application_data_length,
                    Err(_) => return Err(RemoteAmsGatewayError::RemoteAmsProcedureError(RemoteAmsProcedureError::InvalidLengthOfContent)),
                };

                match SendRequest::new(self.local_continuum_number, unit_number, module_number, pseudo_subject_number(self.local_continuum_number), None, None, application_data_length, Some(application_data), None) {
                    Ok(send_request) => Ok(Some(RemoteAmsGatewayOutput::SendRequest(send_request))),
                    Err(asynchronous_message_service_error) => Err(RemoteAmsGatewayError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
                }
            },
            None => match self.remote_ams_gateway_error.take() {
                Some(remote_ams_gateway_error) => Err(remote_ams_gateway_error),
                None => Ok(None),
            },
        }
    }
}

impl<'g, 's, Neighbor, ManagementInformationBaseError> Drop for RemoteAmsGatewayOutputs<'g, 's, Neighbor, ManagementInformationBaseError> {
    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    fn drop(&mut self) {
        self.outbox.clear();
    }
}

#[cfg(test)]
mod test {
    use crate::function::Envelope;
    use crate::function::RemoteAmsProcedureError;
    use crate::function::petition_envelope;
    use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::declaration_petition_specification;
    use crate::function::test::BEST_EFFORT;
    use crate::function::test::FIRST_NEIGHBOR;
    use crate::function::test::MESH;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::SECOND_NEIGHBOR;
    use crate::function::test::TestRemoteAmsProtocolDataUnit;
    use crate::function::test::test_application_ams_message;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnit;
    use crate::service::asynchronous_message_service::assert_invitation_indication::AssertInvitationIndication;
    use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;
    use crate::service::asynchronous_message_service::cancel_invitation_indication::CancelInvitationIndication;
    use crate::service::asynchronous_message_service::message_indication::MessageIndication;
    use crate::service::asynchronous_message_service::register_indication::RegisterIndication;
    use crate::service::asynchronous_message_service::unregister_indication::UnregisterIndication;
    use crate::service::remote_ams_gateway::RemoteAmsGatewayError;
    use crate::service::remote_ams_gateway::remote_ams_gateway::RemoteAmsGatewayOutput;
    use crate::service::test::RemoteAmsRecorder;
    use crate::service::test::remote_ams_gateway;
    use crate::service::transport_service::transport_indication::TransportIndication;

    #[test]
    fn declares_and_establishes_petitions_with_neighbors() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut gateway = remote_ams_gateway(&mut remote_ams_pools, MESH);
        let mut remote_ams_recorder = RemoteAmsRecorder::new(1);
        let assert_subscription_indication = AssertSubscriptionIndication::new(2, 0, 5, BEST_EFFORT, 8, 0, 0, 0, 0).unwrap();
        let declaration = TestRemoteAmsProtocolDataUnit::new(&petition_envelope(ControlCode::PetitionAssertion, &declaration_petition_specification(2)), &[]);

        assert_eq!(remote_ams_recorder.record(gateway.declare()), Ok(()));
        assert_eq!(remote_ams_recorder.channel.count(), 2);
        assert_eq!(remote_ams_recorder.channel.message(0).destination, FIRST_NEIGHBOR);
        assert_eq!(remote_ams_recorder.channel.message(1).destination, SECOND_NEIGHBOR);
        assert_eq!(remote_ams_recorder.local_module.assert_subscription_requests[0].unwrap().subject_number, -1);
        assert_eq!(remote_ams_recorder.record(gateway.assert_subscription_indication(assert_subscription_indication)), Ok(()));
        assert_eq!(remote_ams_recorder.channel.count(), 2);
        assert_eq!(remote_ams_recorder.record(gateway.transport_indication(TransportIndication::new(&declaration.buffer[..declaration.length], FIRST_NEIGHBOR, 0))), Ok(()));
        assert_eq!(remote_ams_recorder.local_module.assert_subscription_requests[1].unwrap().subject_number, -2);
        assert_eq!(remote_ams_recorder.channel.count(), 3);

        let message = remote_ams_recorder.channel.message(2);
        let remote_ams_protocol_data_unit = RemoteAmsProtocolDataUnit::new(&message.meta_ams_protocol_data_unit[..message.length]).unwrap();

        assert_eq!(message.destination, FIRST_NEIGHBOR);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().control_code(), ControlCode::PetitionAssertion);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().subject_number(), 5);
    }

    #[test]
    fn forwards_messages_to_and_from_neighbors() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut gateway = remote_ams_gateway(&mut remote_ams_pools, MESH);
        let mut remote_ams_recorder = RemoteAmsRecorder::new(1);
        let subscription_specification = SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 0 };
        let petition = TestRemoteAmsProtocolDataUnit::new(&petition_envelope(ControlCode::PetitionAssertion, &subscription_specification), &[]);
        let message_indication = MessageIndication::new(1, 0, 2, 5, 8, 0, 2, Some(&[0xAB, 0xCD]), None).unwrap();
        let mut application_ams_message = [0u8; 64];
        let application_ams_message_length = test_application_ams_message(2, 0, 1, 5, &mut application_ams_message);
        let send = TestRemoteAmsProtocolDataUnit::new(&Envelope { control_code: ControlCode::SendOnReception, continuum_number: 1, unit_number: 0, source_identifier_number: 3, destination_identifier_number: 2, subject_number: 5 }, &application_ams_message[..application_ams_message_length]);
        let assert_invitation_indication = AssertInvitationIndication::new(2, 0, 5, BEST_EFFORT, 8, 0, 0, 0, 0).unwrap();

        assert_eq!(remote_ams_recorder.record(gateway.declare()), Ok(()));
        assert_eq!(gateway.register_indication(RegisterIndication::new(2, 0, 3)), Ok(()));
        assert_eq!(remote_ams_recorder.record(gateway.transport_indication(TransportIndication::new(&petition.buffer[..petition.length], FIRST_NEIGHBOR, 0))), Ok(()));
        assert_eq!(remote_ams_recorder.record(gateway.message_indication(message_indication)), Ok(()));
        assert_eq!(remote_ams_recorder.channel.count(), 3);
        assert_eq!(remote_ams_recorder.channel.message(2).destination, FIRST_NEIGHBOR);
        assert_eq!(remote_ams_recorder.record(gateway.transport_indication(TransportIndication::new(&send.buffer[..send.length], FIRST_NEIGHBOR, 0))), Ok(()));
        assert_eq!(remote_ams_recorder.local_module.send_count, 0);
        assert_eq!(gateway.assert_invitation_indication(assert_invitation_indication), Ok(()));
        assert_eq!(remote_ams_recorder.record(gateway.transport_indication(TransportIndication::new(&send.buffer[..send.length], FIRST_NEIGHBOR, 0))), Ok(()));
        assert_eq!(remote_ams_recorder.local_module.last_send, Some((1, 0, 2, -1)));
        assert_eq!(remote_ams_recorder.local_module.last_application_data(), &application_ams_message[..application_ams_message_length]);
        assert_eq!(remote_ams_recorder.record(gateway.transport_indication(TransportIndication::new(&[0xFF; 3], FIRST_NEIGHBOR, 0))), Ok(()));
    }

    #[test]
    fn discards_outputs_when_dropped() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut gateway = remote_ams_gateway(&mut remote_ams_pools, MESH);
        let mut remote_ams_gateway_outputs = gateway.declare();

        assert!(matches!(remote_ams_gateway_outputs.poll(), Ok(Some(RemoteAmsGatewayOutput::TransportRequest(_)))));

        drop(remote_ams_gateway_outputs);

        assert_eq!(gateway.outbox.length, 0);
        assert!(gateway.outbox.transmissions.iter().all(|transmission| transmission.is_none()));
        assert!(gateway.outbox.requests.iter().all(|request| request.is_none()));
    }

    #[test]
    fn reports_full_outbox() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut gateway = remote_ams_gateway(&mut remote_ams_pools, MESH);
        let mut remote_ams_recorder = RemoteAmsRecorder::new(1);

        gateway.outbox.length = gateway.outbox.buffer.len();

        assert_eq!(remote_ams_recorder.record(gateway.declare()), Err(RemoteAmsGatewayError::RemoteAmsProcedureError(RemoteAmsProcedureError::OutboxFull)));
        assert_eq!(gateway.outbox.length, 0);
    }

    #[test]
    fn forgets_modules_and_invitations() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut gateway = remote_ams_gateway(&mut remote_ams_pools, MESH);
        let noted_modules = gateway.remote_ams_gateway_state.noted_modules.iter().flatten().count();
        let noted_invitations = gateway.remote_ams_gateway_state.noted_invitations.iter().flatten().count();

        assert_eq!(gateway.register_indication(RegisterIndication::new(2, 0, 3)), Ok(()));
        assert_eq!(gateway.assert_invitation_indication(AssertInvitationIndication::new(2, 0, 5, BEST_EFFORT, 8, 0, 0, 0, 0).unwrap()), Ok(()));
        assert_eq!(gateway.remote_ams_gateway_state.noted_modules.iter().flatten().count(), noted_modules + 1);
        assert_eq!(gateway.remote_ams_gateway_state.noted_invitations.iter().flatten().count(), noted_invitations + 1);

        gateway.cancel_invitation_indication(CancelInvitationIndication::new(2, 0, 5, 0, 0, 0).unwrap());

        assert_eq!(gateway.remote_ams_gateway_state.noted_invitations.iter().flatten().count(), noted_invitations);

        gateway.unregister_indication(UnregisterIndication::new(2, 0));

        assert_eq!(gateway.remote_ams_gateway_state.noted_modules.iter().flatten().count(), noted_modules);
    }
}
