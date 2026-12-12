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

use ccsds_io_rs::sender::Sender;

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
use crate::service::transport_service::TransportIndication;
use crate::service::transport_service::TransportRequest;

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
pub struct RemoteAmsGateway<'s, ManagementInformationBase: RemoteAmsGatewayManagementInformationBase, LocalModule, Channel> {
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
    pub local_module: LocalModule,
    pub channel: Channel,
}

impl<'s, ManagementInformationBase: RemoteAmsGatewayManagementInformationBase, LocalModule, Channel> RemoteAmsGateway<'s, ManagementInformationBase, LocalModule, Channel> {
    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub fn new(management_information_base: ManagementInformationBase, remote_ams_gateway_state: RemoteAmsGatewayState<'s, ManagementInformationBase::Neighbor>, service_mode: ServiceMode, checksum_flag: bool, outbox: RemoteAmsOutbox<'s, ManagementInformationBase::Neighbor>, local_module: LocalModule, channel: Channel) -> Self {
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
            local_module,
            channel,
        }
    }
}

impl<'s, ManagementInformationBase, LocalModule, Channel, LocalModuleError> RemoteAmsGateway<'s, ManagementInformationBase, LocalModule, Channel>
where
    ManagementInformationBase: RemoteAmsGatewayManagementInformationBase,
    LocalModule: Sender<AssertSubscriptionRequest, Error = LocalModuleError> + Sender<CancelSubscriptionRequest, Error = LocalModuleError> + for<'p> Sender<SendRequest<'p>, Error = LocalModuleError>,
    Channel: for<'p> Sender<TransportRequest<'p, ManagementInformationBase::Neighbor>>,
{
    /// CCSDS 735.1-B-1 - 4.4.2.1 Initial Declaration
    pub async fn declare(&mut self) -> Result<(), RemoteAmsGatewayError<ManagementInformationBase::Error, LocalModuleError>> {
        let result = self.declaration_procedure.declare(&self.management_information_base, &mut self.remote_ams_gateway_state, &mut self.outbox);

        self.conclude(result).await
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.1 Subsequent Declaration Activity
    pub async fn insert_neighbor(&mut self, known_neighbor: KnownNeighbor<ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsGatewayError<ManagementInformationBase::Error, LocalModuleError>> {
        let result = self.declaration_procedure.insert_neighbor(&self.management_information_base, &mut self.remote_ams_gateway_state, known_neighbor, &mut self.outbox);

        self.conclude(result).await
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.2 Subsequent Declaration Activity
    pub async fn remove_neighbor(&mut self, neighbor: &ManagementInformationBase::Neighbor) -> Result<(), RemoteAmsGatewayError<ManagementInformationBase::Error, LocalModuleError>> {
        let result = self.declaration_procedure.remove_neighbor(&self.management_information_base, &mut self.remote_ams_gateway_state, neighbor, &mut self.outbox);

        self.conclude(result).await
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.3 Subsequent Declaration Activity
    pub async fn terminate(&mut self) -> Result<(), RemoteAmsGatewayError<ManagementInformationBase::Error, LocalModuleError>> {
        let result = self.declaration_procedure.terminate(&self.management_information_base, &mut self.remote_ams_gateway_state, &mut self.outbox);

        self.conclude(result).await
    }

    /// CCSDS 735.1-B-1 - 4.4.1 Overview
    pub async fn channel_indication(&mut self, transport_indication: &TransportIndication<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsGatewayError<ManagementInformationBase::Error, LocalModuleError>> {
        let remote_ams_protocol_data_unit = match RemoteAmsProtocolDataUnit::new(transport_indication.transport_service_data_unit) {
            Ok(remote_ams_protocol_data_unit) => remote_ams_protocol_data_unit,
            Err(_) => return Ok(()),
        };

        if remote_ams_protocol_data_unit.validate().is_err() {
            return Ok(());
        }

        let neighbor = &transport_indication.source_transport_service_address;

        let result = match remote_ams_protocol_data_unit.envelope_header().control_code() {
            ControlCode::PetitionAssertion => self.assertion_replication_procedure.replicate(&self.management_information_base, &mut self.remote_ams_gateway_state, neighbor, &remote_ams_protocol_data_unit, &mut self.outbox),
            ControlCode::PetitionCancellation => self.cancellation_replication_procedure.replicate(&self.management_information_base, &mut self.remote_ams_gateway_state, neighbor, &remote_ams_protocol_data_unit, &mut self.outbox),
            ControlCode::PublishOnReception | ControlCode::SendOnReception | ControlCode::AnnounceOnReception => self.neighbor_forwarding_procedure.forward(&self.management_information_base, &self.remote_ams_gateway_state, neighbor, &remote_ams_protocol_data_unit, &mut self.outbox),
            ControlCode::Reserved(_) => Ok(()),
        };

        self.conclude(result).await
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    async fn conclude(&mut self, result: Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>>) -> Result<(), RemoteAmsGatewayError<ManagementInformationBase::Error, LocalModuleError>> {
        match result {
            Ok(()) => self.flush().await,
            Err(remote_ams_procedure_error) => {
                self.outbox.clear();

                Err(RemoteAmsGatewayError::RemoteAmsProcedureError(remote_ams_procedure_error))
            },
        }
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    async fn flush(&mut self) -> Result<(), RemoteAmsGatewayError<ManagementInformationBase::Error, LocalModuleError>> {
        let result = self.transmit_and_request().await;

        self.outbox.clear();

        result
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    async fn transmit_and_request(&mut self) -> Result<(), RemoteAmsGatewayError<ManagementInformationBase::Error, LocalModuleError>> {
        for index in 0..self.outbox.transmissions.len() {
            let transmission = match &self.outbox.transmissions[index] {
                Some(transmission) => transmission,
                None => continue,
            };

            let transport_request = TransportRequest {
                transport_service_data_unit: self.outbox.message(transmission.start, transmission.end),
                destination_transport_service_address: transmission.address.clone(),
                flow_label: FLOW_LABEL_DEFAULT,
            };

            if self.channel.send(&transport_request).await.is_err() {
                return Err(RemoteAmsGatewayError::TransmissionFailed);
            }
        }

        let local_continuum_number = self.management_information_base.local_continuum_number();

        for index in 0..self.outbox.requests.len() {
            let result = match self.outbox.requests[index] {
                Some(RemoteAmsRequest::AssertSubscription(subscription_specification)) => match AssertSubscriptionRequest::new(subscription_specification.subject_number, self.service_mode, None, None, subscription_specification.continuum_number, subscription_specification.unit_number, subscription_specification.role_number) {
                    Ok(assert_subscription_request) => self.local_module.send(&assert_subscription_request).await,
                    Err(asynchronous_message_service_error) => return Err(RemoteAmsGatewayError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
                },
                Some(RemoteAmsRequest::CancelSubscription(subscription_specification)) => match CancelSubscriptionRequest::new(subscription_specification.subject_number, subscription_specification.continuum_number, subscription_specification.unit_number, subscription_specification.role_number) {
                    Ok(cancel_subscription_request) => self.local_module.send(&cancel_subscription_request).await,
                    Err(asynchronous_message_service_error) => return Err(RemoteAmsGatewayError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
                },
                Some(RemoteAmsRequest::Send { unit_number, module_number, start, end }) => {
                    let application_data = self.outbox.message(start, end);

                    let application_data_length = match u16::try_from(application_data.len()) {
                        Ok(application_data_length) => application_data_length,
                        Err(_) => return Err(RemoteAmsGatewayError::RemoteAmsProcedureError(RemoteAmsProcedureError::InvalidLengthOfContent)),
                    };

                    match SendRequest::new(local_continuum_number, unit_number, module_number, pseudo_subject_number(local_continuum_number), None, None, application_data_length, Some(application_data), None) {
                        Ok(send_request) => self.local_module.send(&send_request).await,
                        Err(asynchronous_message_service_error) => return Err(RemoteAmsGatewayError::AsynchronousMessageServiceError(asynchronous_message_service_error)),
                    }
                },
                None => continue,
            };

            if let Err(local_module_error) = result {
                return Err(RemoteAmsGatewayError::LocalModuleError(local_module_error));
            }
        }

        Ok(())
    }
}

impl<'s, 'p, ManagementInformationBase, LocalModule, Channel, LocalModuleError> Sender<MessageIndication<'p>> for RemoteAmsGateway<'s, ManagementInformationBase, LocalModule, Channel>
where
    ManagementInformationBase: RemoteAmsGatewayManagementInformationBase,
    LocalModule: Sender<AssertSubscriptionRequest, Error = LocalModuleError> + Sender<CancelSubscriptionRequest, Error = LocalModuleError> + for<'q> Sender<SendRequest<'q>, Error = LocalModuleError>,
    Channel: for<'q> Sender<TransportRequest<'q, ManagementInformationBase::Neighbor>>,
{
    type Error = RemoteAmsGatewayError<ManagementInformationBase::Error, LocalModuleError>;

    /// CCSDS 735.1-B-1 - 4.4.8 Forwarding of Private and Announced Messages via RAMS
    async fn send(&mut self, message_indication: &MessageIndication<'p>) -> Result<(), Self::Error> {
        let result = if message_indication.subject_number < 0 {
            self.private_and_announced_message_forwarding_procedure.forward(&self.management_information_base, &self.remote_ams_gateway_state, message_indication, &mut self.outbox)
        } else if message_indication.subject_number > 0 {
            self.published_message_forwarding_procedure.forward(&self.management_information_base, &self.remote_ams_gateway_state, message_indication, &mut self.outbox)
        } else {
            Ok(())
        };

        self.conclude(result).await
    }
}

impl<'s, ManagementInformationBase, LocalModule, Channel, LocalModuleError> Sender<AssertSubscriptionIndication> for RemoteAmsGateway<'s, ManagementInformationBase, LocalModule, Channel>
where
    ManagementInformationBase: RemoteAmsGatewayManagementInformationBase,
    LocalModule: Sender<AssertSubscriptionRequest, Error = LocalModuleError> + Sender<CancelSubscriptionRequest, Error = LocalModuleError> + for<'q> Sender<SendRequest<'q>, Error = LocalModuleError>,
    Channel: for<'q> Sender<TransportRequest<'q, ManagementInformationBase::Neighbor>>,
{
    type Error = RemoteAmsGatewayError<ManagementInformationBase::Error, LocalModuleError>;

    /// CCSDS 735.1-B-1 - 4.4.4 Assertion Reporting
    async fn send(&mut self, assert_subscription_indication: &AssertSubscriptionIndication) -> Result<(), Self::Error> {
        let result = self.assertion_reporting_procedure.report(&self.management_information_base, &mut self.remote_ams_gateway_state, assert_subscription_indication, &mut self.outbox);

        self.conclude(result).await
    }
}

impl<'s, ManagementInformationBase, LocalModule, Channel, LocalModuleError> Sender<CancelSubscriptionIndication> for RemoteAmsGateway<'s, ManagementInformationBase, LocalModule, Channel>
where
    ManagementInformationBase: RemoteAmsGatewayManagementInformationBase,
    LocalModule: Sender<AssertSubscriptionRequest, Error = LocalModuleError> + Sender<CancelSubscriptionRequest, Error = LocalModuleError> + for<'q> Sender<SendRequest<'q>, Error = LocalModuleError>,
    Channel: for<'q> Sender<TransportRequest<'q, ManagementInformationBase::Neighbor>>,
{
    type Error = RemoteAmsGatewayError<ManagementInformationBase::Error, LocalModuleError>;

    /// CCSDS 735.1-B-1 - 4.4.5 Cancellation Reporting
    async fn send(&mut self, cancel_subscription_indication: &CancelSubscriptionIndication) -> Result<(), Self::Error> {
        let result = self.cancellation_reporting_procedure.report(&self.management_information_base, &mut self.remote_ams_gateway_state, cancel_subscription_indication, &mut self.outbox);

        self.conclude(result).await
    }
}

impl<'s, ManagementInformationBase, LocalModule, Channel> Sender<RegisterIndication> for RemoteAmsGateway<'s, ManagementInformationBase, LocalModule, Channel>
where
    ManagementInformationBase: RemoteAmsGatewayManagementInformationBase,
{
    type Error = RemoteAmsGatewayError<ManagementInformationBase::Error>;

    /// CCSDS 735.1-B-1 - 4.4.9.3 Forwarding of Published Messages via RAMS
    async fn send(&mut self, register_indication: &RegisterIndication) -> Result<(), Self::Error> {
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
}

impl<'s, ManagementInformationBase, LocalModule, Channel> Sender<UnregisterIndication> for RemoteAmsGateway<'s, ManagementInformationBase, LocalModule, Channel>
where
    ManagementInformationBase: RemoteAmsGatewayManagementInformationBase,
{
    type Error = RemoteAmsGatewayError<ManagementInformationBase::Error>;

    /// CCSDS 735.1-B-1 - 4.4.9.3 Forwarding of Published Messages via RAMS
    async fn send(&mut self, unregister_indication: &UnregisterIndication) -> Result<(), Self::Error> {
        self.remote_ams_gateway_state.forget_module(unregister_indication.unit_number_of_removed_module, unregister_indication.module_number_of_removed_module);

        Ok(())
    }
}

impl<'s, ManagementInformationBase, LocalModule, Channel> Sender<AssertInvitationIndication> for RemoteAmsGateway<'s, ManagementInformationBase, LocalModule, Channel>
where
    ManagementInformationBase: RemoteAmsGatewayManagementInformationBase,
{
    type Error = RemoteAmsGatewayError<ManagementInformationBase::Error>;

    /// CCSDS 735.1-B-1 - 4.4.10.3.2 Forwarding from Neighbors
    async fn send(&mut self, assert_invitation_indication: &AssertInvitationIndication) -> Result<(), Self::Error> {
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
}

impl<'s, ManagementInformationBase, LocalModule, Channel> Sender<CancelInvitationIndication> for RemoteAmsGateway<'s, ManagementInformationBase, LocalModule, Channel>
where
    ManagementInformationBase: RemoteAmsGatewayManagementInformationBase,
{
    type Error = RemoteAmsGatewayError<ManagementInformationBase::Error>;

    /// CCSDS 735.1-B-1 - 4.4.10.3.2 Forwarding from Neighbors
    async fn send(&mut self, cancel_invitation_indication: &CancelInvitationIndication) -> Result<(), Self::Error> {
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

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::sender::Sender;

    use crate::function::Envelope;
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
    use crate::service::asynchronous_message_service::message_indication::MessageIndication;
    use crate::service::asynchronous_message_service::register_indication::RegisterIndication;
    use crate::service::remote_ams_gateway::RemoteAmsGatewayError;
    use crate::service::test::block_on;
    use crate::service::test::remote_ams_gateway;
    use crate::service::transport_service::TransportIndication;

    #[test]
    fn declares_and_establishes_petitions_with_neighbors() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut gateway = remote_ams_gateway(&mut remote_ams_pools, MESH, 1);
        let assert_subscription_indication = AssertSubscriptionIndication::new(2, 0, 5, BEST_EFFORT, 8, 0, 0, 0, 0).unwrap();
        let declaration = TestRemoteAmsProtocolDataUnit::new(&petition_envelope(ControlCode::PetitionAssertion, &declaration_petition_specification(2)), &[]);

        assert_eq!(block_on(gateway.declare()), Ok(()));
        assert_eq!(gateway.channel.count(), 2);
        assert_eq!(gateway.channel.message(0).destination, FIRST_NEIGHBOR);
        assert_eq!(gateway.channel.message(1).destination, SECOND_NEIGHBOR);
        assert_eq!(gateway.local_module.assert_subscription_requests[0].unwrap().subject_number, -1);
        assert_eq!(block_on(gateway.send(&assert_subscription_indication)), Ok(()));
        assert_eq!(gateway.channel.count(), 2);
        assert_eq!(block_on(gateway.channel_indication(&TransportIndication::new(&declaration.buffer[..declaration.length], FIRST_NEIGHBOR, 0))), Ok(()));
        assert_eq!(gateway.local_module.assert_subscription_requests[1].unwrap().subject_number, -2);
        assert_eq!(gateway.channel.count(), 3);

        let message = gateway.channel.message(2);
        let remote_ams_protocol_data_unit = RemoteAmsProtocolDataUnit::new(&message.meta_ams_protocol_data_unit[..message.length]).unwrap();

        assert_eq!(message.destination, FIRST_NEIGHBOR);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().control_code(), ControlCode::PetitionAssertion);
        assert_eq!(remote_ams_protocol_data_unit.envelope_header().subject_number(), 5);
    }

    #[test]
    fn forwards_messages_to_and_from_neighbors() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut gateway = remote_ams_gateway(&mut remote_ams_pools, MESH, 1);
        let subscription_specification = SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 0 };
        let petition = TestRemoteAmsProtocolDataUnit::new(&petition_envelope(ControlCode::PetitionAssertion, &subscription_specification), &[]);
        let message_indication = MessageIndication::new(1, 0, 2, 5, 8, 0, 2, Some(&[0xAB, 0xCD]), None).unwrap();
        let mut application_ams_message = [0u8; 64];
        let application_ams_message_length = test_application_ams_message(2, 0, 1, 5, &mut application_ams_message);
        let send = TestRemoteAmsProtocolDataUnit::new(&Envelope { control_code: ControlCode::SendOnReception, continuum_number: 1, unit_number: 0, source_identifier_number: 3, destination_identifier_number: 2, subject_number: 5 }, &application_ams_message[..application_ams_message_length]);
        let assert_invitation_indication = AssertInvitationIndication::new(2, 0, 5, BEST_EFFORT, 8, 0, 0, 0, 0).unwrap();

        assert_eq!(block_on(gateway.declare()), Ok(()));
        assert_eq!(block_on(gateway.send(&RegisterIndication::new(2, 0, 3))), Ok(()));
        assert_eq!(block_on(gateway.channel_indication(&TransportIndication::new(&petition.buffer[..petition.length], FIRST_NEIGHBOR, 0))), Ok(()));
        assert_eq!(block_on(gateway.send(&message_indication)), Ok(()));
        assert_eq!(gateway.channel.count(), 3);
        assert_eq!(gateway.channel.message(2).destination, FIRST_NEIGHBOR);
        assert_eq!(block_on(gateway.channel_indication(&TransportIndication::new(&send.buffer[..send.length], FIRST_NEIGHBOR, 0))), Ok(()));
        assert_eq!(gateway.local_module.send_count, 0);
        assert_eq!(block_on(gateway.send(&assert_invitation_indication)), Ok(()));
        assert_eq!(block_on(gateway.channel_indication(&TransportIndication::new(&send.buffer[..send.length], FIRST_NEIGHBOR, 0))), Ok(()));
        assert_eq!(gateway.local_module.last_send, Some((1, 0, 2, -1)));
        assert_eq!(gateway.local_module.last_application_data(), &application_ams_message[..application_ams_message_length]);
        assert_eq!(block_on(gateway.channel_indication(&TransportIndication::new(&[0xFF; 3], FIRST_NEIGHBOR, 0))), Ok(()));
    }

    #[test]
    fn reports_failures() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut gateway = remote_ams_gateway(&mut remote_ams_pools, MESH, 1);

        gateway.channel.failing = true;

        assert_eq!(block_on(gateway.declare()), Err(RemoteAmsGatewayError::TransmissionFailed));

        gateway.channel.failing = false;
        gateway.local_module.failing = true;

        assert_eq!(block_on(gateway.declare()), Err(RemoteAmsGatewayError::LocalModuleError(())));
        assert_eq!(gateway.outbox.length, 0);
    }
}
