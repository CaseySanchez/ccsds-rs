use core::pin::pin;

use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::provider_error::DeliverProviderErrors;
use ccsds_io_rs::provider_error::HandleProviderError;
use ccsds_io_rs::provider_error::Polling;
use ccsds_io_rs::provider_error::ReturnProviderErrors;
use ccsds_io_rs::receive::Receive;
use ccsds_io_rs::select::Selected2;
use ccsds_io_rs::select::select2;

pub use crate::service::remote_ams_gateway::AsyncRemoteAmsGatewayError;
pub use crate::service::remote_ams_gateway::RemoteAmsGatewayInput;
pub use crate::service::remote_ams_gateway::remote_ams_gateway::RemoteAmsGateway;

use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
use crate::function::remote_ams_gateway_state::KnownNeighbor;
use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;
use crate::service::asynchronous_message_service::assert_subscription_request::AssertSubscriptionRequest;
use crate::service::asynchronous_message_service::cancel_subscription_indication::CancelSubscriptionIndication;
use crate::service::asynchronous_message_service::cancel_subscription_request::CancelSubscriptionRequest;
use crate::service::asynchronous_message_service::message_indication::MessageIndication;
use crate::service::asynchronous_message_service::send_request::SendRequest;
use crate::service::remote_ams_gateway::RemoteAmsGatewayError;
use crate::service::remote_ams_gateway::remote_ams_gateway::RemoteAmsGatewayOutput;
use crate::service::remote_ams_gateway::remote_ams_gateway::RemoteAmsGatewayOutputs;
use crate::service::transport_service::transport_indication::TransportIndication;
use crate::service::transport_service::transport_request::TransportRequest;

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
enum Event<'b, Neighbor> {
    RemoteAmsGatewayInput(RemoteAmsGatewayInput<Neighbor, &'b [u8]>),
    TransportIndication(TransportIndication<'b, Neighbor>),
}

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
pub struct AsyncRemoteAmsGateway<'s, ManagementInformationBase: RemoteAmsGatewayManagementInformationBase, Lower, AmsModule> {
    remote_ams_gateway: RemoteAmsGateway<'s, ManagementInformationBase>,
    lower: Lower,
    module: AmsModule,
}

impl<'s, ManagementInformationBase, Lower, AmsModule> AsyncRemoteAmsGateway<'s, ManagementInformationBase, Lower, AmsModule>
where
    ManagementInformationBase: RemoteAmsGatewayManagementInformationBase,
    Lower: for<'a> Deliver<TransportRequest<'a, ManagementInformationBase::Neighbor>> + for<'b> Receive<Item<'b> = TransportIndication<'b, ManagementInformationBase::Neighbor>>,
    AmsModule: Deliver<AssertSubscriptionRequest> + Deliver<CancelSubscriptionRequest> + for<'a> Deliver<SendRequest<&'a [u8]>>,
{
    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub fn new(remote_ams_gateway: RemoteAmsGateway<'s, ManagementInformationBase>, lower: Lower, module: AmsModule) -> Self {
        Self {
            remote_ams_gateway,
            lower,
            module,
        }
    }

    pub fn remote_ams_gateway(&self) -> &RemoteAmsGateway<'s, ManagementInformationBase> {
        &self.remote_ams_gateway
    }

    pub fn remote_ams_gateway_mut(&mut self) -> &mut RemoteAmsGateway<'s, ManagementInformationBase> {
        &mut self.remote_ams_gateway
    }

    pub fn lower(&self) -> &Lower {
        &self.lower
    }

    pub fn lower_mut(&mut self) -> &mut Lower {
        &mut self.lower
    }

    pub fn module(&self) -> &AmsModule {
        &self.module
    }

    pub fn module_mut(&mut self) -> &mut AmsModule {
        &mut self.module
    }

    /// CCSDS 735.1-B-1 - 4.4.2.1 Initial Declaration
    pub async fn declare(&mut self) -> Result<(), AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error>> {
        let remote_ams_gateway_outputs = self.remote_ams_gateway.declare();

        Self::deliver(remote_ams_gateway_outputs, &mut self.lower, &mut self.module, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.1 Subsequent Declaration Activity
    pub async fn insert_neighbor(&mut self, known_neighbor: KnownNeighbor<ManagementInformationBase::Neighbor>) -> Result<(), AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error>> {
        let remote_ams_gateway_outputs = self.remote_ams_gateway.insert_neighbor(known_neighbor);

        Self::deliver(remote_ams_gateway_outputs, &mut self.lower, &mut self.module, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.2 Subsequent Declaration Activity
    pub async fn remove_neighbor(&mut self, neighbor: &ManagementInformationBase::Neighbor) -> Result<(), AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error>> {
        let remote_ams_gateway_outputs = self.remote_ams_gateway.remove_neighbor(neighbor);

        Self::deliver(remote_ams_gateway_outputs, &mut self.lower, &mut self.module, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.4.2.2.3 Subsequent Declaration Activity
    pub async fn terminate(&mut self) -> Result<(), AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error>> {
        let remote_ams_gateway_outputs = self.remote_ams_gateway.terminate();

        Self::deliver(remote_ams_gateway_outputs, &mut self.lower, &mut self.module, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.4.1 Overview
    pub async fn transport_indication(&mut self, buffer: &mut [u8]) -> Result<(), AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error>> {
        let transport_indication = match self.lower.receive(buffer).await {
            Ok(transport_indication) => transport_indication,
            Err(lower_error) => return Err(AsyncRemoteAmsGatewayError::LowerError(lower_error)),
        };

        let remote_ams_gateway_outputs = self.remote_ams_gateway.transport_indication(transport_indication);

        Self::deliver(remote_ams_gateway_outputs, &mut self.lower, &mut self.module, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.4.8 Forwarding of Private and Announced Messages via RAMS
    pub async fn message_indication<ApplicationData: AsRef<[u8]>>(&mut self, message_indication: MessageIndication<ApplicationData>) -> Result<(), AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error>> {
        let remote_ams_gateway_outputs = self.remote_ams_gateway.message_indication(message_indication);

        Self::deliver(remote_ams_gateway_outputs, &mut self.lower, &mut self.module, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.4.4 Assertion Reporting
    pub async fn assert_subscription_indication(&mut self, assert_subscription_indication: AssertSubscriptionIndication) -> Result<(), AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error>> {
        let remote_ams_gateway_outputs = self.remote_ams_gateway.assert_subscription_indication(assert_subscription_indication);

        Self::deliver(remote_ams_gateway_outputs, &mut self.lower, &mut self.module, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.4.5 Cancellation Reporting
    pub async fn cancel_subscription_indication(&mut self, cancel_subscription_indication: CancelSubscriptionIndication) -> Result<(), AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error>> {
        let remote_ams_gateway_outputs = self.remote_ams_gateway.cancel_subscription_indication(cancel_subscription_indication);

        Self::deliver(remote_ams_gateway_outputs, &mut self.lower, &mut self.module, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub async fn input<ApplicationData: AsRef<[u8]>>(&mut self, remote_ams_gateway_input: RemoteAmsGatewayInput<ManagementInformationBase::Neighbor, ApplicationData>) -> Result<(), AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error>> {
        self.apply(remote_ams_gateway_input, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    pub async fn run<Inputs>(&mut self, inputs: &mut Inputs, input_buffer: &mut [u8], transport_buffer: &mut [u8]) -> AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error, Inputs::Error>
    where
        Inputs: for<'b> Receive<Item<'b> = RemoteAmsGatewayInput<ManagementInformationBase::Neighbor, &'b [u8]>>,
        AmsModule: Deliver<RemoteAmsGatewayError<ManagementInformationBase::Error>>,
    {
        loop {
            let mut deliver_provider_errors = DeliverProviderErrors::new();

            let event = {
                let remote_ams_gateway_input = pin!(inputs.receive(&mut *input_buffer));
                let transport_indication = pin!(self.lower.receive(&mut *transport_buffer));

                match select2(remote_ams_gateway_input, transport_indication).await {
                    Selected2::First(Ok(remote_ams_gateway_input)) => Event::RemoteAmsGatewayInput(remote_ams_gateway_input),
                    Selected2::First(Err(input_error)) => return AsyncRemoteAmsGatewayError::InputError(input_error),
                    Selected2::Second(Ok(transport_indication)) => Event::TransportIndication(transport_indication),
                    Selected2::Second(Err(lower_error)) => return AsyncRemoteAmsGatewayError::LowerError(lower_error),
                }
            };

            let result = match event {
                Event::RemoteAmsGatewayInput(remote_ams_gateway_input) => self.apply(remote_ams_gateway_input, &mut deliver_provider_errors).await,
                Event::TransportIndication(transport_indication) => {
                    let remote_ams_gateway_outputs = self.remote_ams_gateway.transport_indication(transport_indication);

                    Self::deliver(remote_ams_gateway_outputs, &mut self.lower, &mut self.module, &mut deliver_provider_errors).await
                },
            };

            if let Err(async_remote_ams_gateway_error) = result {
                return match async_remote_ams_gateway_error {
                    AsyncRemoteAmsGatewayError::RemoteAmsGatewayError(remote_ams_gateway_error) => AsyncRemoteAmsGatewayError::RemoteAmsGatewayError(remote_ams_gateway_error),
                    AsyncRemoteAmsGatewayError::LowerError(lower_error) => AsyncRemoteAmsGatewayError::LowerError(lower_error),
                    AsyncRemoteAmsGatewayError::ModuleError(module_error) => AsyncRemoteAmsGatewayError::ModuleError(module_error),
                };
            }
        }
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    async fn apply<ApplicationData: AsRef<[u8]>, Handler: HandleProviderError<RemoteAmsGatewayError<ManagementInformationBase::Error>, AmsModule>>(&mut self, remote_ams_gateway_input: RemoteAmsGatewayInput<ManagementInformationBase::Neighbor, ApplicationData>, provider_error_handler: &mut Handler) -> Result<(), AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error>> {
        match remote_ams_gateway_input {
            RemoteAmsGatewayInput::Declare => Self::deliver(self.remote_ams_gateway.declare(), &mut self.lower, &mut self.module, provider_error_handler).await,
            RemoteAmsGatewayInput::InsertNeighbor(known_neighbor) => Self::deliver(self.remote_ams_gateway.insert_neighbor(known_neighbor), &mut self.lower, &mut self.module, provider_error_handler).await,
            RemoteAmsGatewayInput::RemoveNeighbor(neighbor) => Self::deliver(self.remote_ams_gateway.remove_neighbor(&neighbor), &mut self.lower, &mut self.module, provider_error_handler).await,
            RemoteAmsGatewayInput::Terminate => Self::deliver(self.remote_ams_gateway.terminate(), &mut self.lower, &mut self.module, provider_error_handler).await,
            RemoteAmsGatewayInput::MessageIndication(message_indication) => Self::deliver(self.remote_ams_gateway.message_indication(message_indication), &mut self.lower, &mut self.module, provider_error_handler).await,
            RemoteAmsGatewayInput::AssertSubscriptionIndication(assert_subscription_indication) => Self::deliver(self.remote_ams_gateway.assert_subscription_indication(assert_subscription_indication), &mut self.lower, &mut self.module, provider_error_handler).await,
            RemoteAmsGatewayInput::CancelSubscriptionIndication(cancel_subscription_indication) => Self::deliver(self.remote_ams_gateway.cancel_subscription_indication(cancel_subscription_indication), &mut self.lower, &mut self.module, provider_error_handler).await,
            RemoteAmsGatewayInput::RegisterIndication(register_indication) => match self.remote_ams_gateway.register_indication(register_indication) {
                Ok(()) => Ok(()),
                Err(remote_ams_gateway_error) => match provider_error_handler.handle(remote_ams_gateway_error, &mut self.module).await {
                    Ok(_) => Ok(()),
                    Err(unhandled_error) => Err(AsyncRemoteAmsGatewayError::from(unhandled_error)),
                },
            },
            RemoteAmsGatewayInput::UnregisterIndication(unregister_indication) => {
                self.remote_ams_gateway.unregister_indication(unregister_indication);

                Ok(())
            },
            RemoteAmsGatewayInput::AssertInvitationIndication(assert_invitation_indication) => match self.remote_ams_gateway.assert_invitation_indication(assert_invitation_indication) {
                Ok(()) => Ok(()),
                Err(remote_ams_gateway_error) => match provider_error_handler.handle(remote_ams_gateway_error, &mut self.module).await {
                    Ok(_) => Ok(()),
                    Err(unhandled_error) => Err(AsyncRemoteAmsGatewayError::from(unhandled_error)),
                },
            },
            RemoteAmsGatewayInput::CancelInvitationIndication(cancel_invitation_indication) => {
                self.remote_ams_gateway.cancel_invitation_indication(cancel_invitation_indication);

                Ok(())
            },
        }
    }

    /// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
    async fn deliver<Handler: HandleProviderError<RemoteAmsGatewayError<ManagementInformationBase::Error>, AmsModule>>(mut remote_ams_gateway_outputs: RemoteAmsGatewayOutputs<'_, 's, ManagementInformationBase::Neighbor, ManagementInformationBase::Error>, lower: &mut Lower, module: &mut AmsModule, provider_error_handler: &mut Handler) -> Result<(), AsyncRemoteAmsGatewayError<ManagementInformationBase::Error, Lower::Error, AmsModule::Error>> {
        loop {
            let remote_ams_gateway_output = match remote_ams_gateway_outputs.poll() {
                Ok(Some(remote_ams_gateway_output)) => remote_ams_gateway_output,
                Ok(None) => return Ok(()),
                Err(remote_ams_gateway_error) => match provider_error_handler.handle(remote_ams_gateway_error, module).await {
                    Ok(Polling::Continue) => continue,
                    Ok(Polling::Stop) => return Ok(()),
                    Err(unhandled_error) => return Err(AsyncRemoteAmsGatewayError::from(unhandled_error)),
                },
            };

            match remote_ams_gateway_output {
                RemoteAmsGatewayOutput::TransportRequest(transport_request) => {
                    if let Err(lower_error) = lower.deliver(transport_request).await {
                        return Err(AsyncRemoteAmsGatewayError::LowerError(lower_error));
                    }
                },
                RemoteAmsGatewayOutput::AssertSubscriptionRequest(assert_subscription_request) => {
                    if let Err(module_error) = module.deliver(assert_subscription_request).await {
                        return Err(AsyncRemoteAmsGatewayError::ModuleError(module_error));
                    }
                },
                RemoteAmsGatewayOutput::CancelSubscriptionRequest(cancel_subscription_request) => {
                    if let Err(module_error) = module.deliver(cancel_subscription_request).await {
                        return Err(AsyncRemoteAmsGatewayError::ModuleError(module_error));
                    }
                },
                RemoteAmsGatewayOutput::SendRequest(send_request) => {
                    if let Err(module_error) = module.deliver(send_request).await {
                        return Err(AsyncRemoteAmsGatewayError::ModuleError(module_error));
                    }
                },
            }
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::test_support::block_on;

    use crate::function::RemoteAmsProcedureError;
    use crate::function::petition_envelope;
    use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
    use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::declaration_petition_specification;
    use crate::function::test::FIRST_NEIGHBOR;
    use crate::function::test::MESH;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::SECOND_NEIGHBOR;
    use crate::function::test::TestRemoteAmsManagementInformationBase;
    use crate::function::test::TestRemoteAmsProtocolDataUnit;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
    use crate::service::asynchronous_message_service::message_indication::MessageIndication;
    use crate::service::asynchronous_message_service::register_indication::RegisterIndication;
    use crate::service::remote_ams_gateway::AsyncRemoteAmsGatewayError;
    use crate::service::remote_ams_gateway::RemoteAmsGatewayError;
    use crate::service::remote_ams_gateway::RemoteAmsGatewayInput;
    use crate::service::remote_ams_gateway::async_remote_ams_gateway::AsyncRemoteAmsGateway;
    use crate::service::test::RecordingLocalModule;
    use crate::service::test::TestInputs;
    use crate::service::test::TestIoError;
    use crate::service::test::TestTransport;
    use crate::service::test::remote_ams_gateway;

    type TestAsyncRemoteAmsGateway<'s> = AsyncRemoteAmsGateway<'s, TestRemoteAmsManagementInformationBase, TestTransport, RecordingLocalModule>;

    fn async_remote_ams_gateway(remote_ams_pools: &mut RemoteAmsPools) -> TestAsyncRemoteAmsGateway<'_> {
        AsyncRemoteAmsGateway::new(remote_ams_gateway(remote_ams_pools, MESH), TestTransport::new(1), RecordingLocalModule::default())
    }

    #[test]
    fn declares_to_neighbors() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut async_remote_ams_gateway = async_remote_ams_gateway(&mut remote_ams_pools);

        assert_eq!(block_on(async_remote_ams_gateway.declare()), Ok(()));
        assert_eq!(async_remote_ams_gateway.lower().sent.count(), 2);
        assert_eq!(async_remote_ams_gateway.lower().sent.message(0).destination, FIRST_NEIGHBOR);
        assert_eq!(async_remote_ams_gateway.lower().sent.message(1).destination, SECOND_NEIGHBOR);
        assert_eq!(async_remote_ams_gateway.module().assert_subscription_requests[0].unwrap().subject_number, -1);
    }

    #[test]
    fn delivers_received_outputs() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut async_remote_ams_gateway = async_remote_ams_gateway(&mut remote_ams_pools);
        let declaration = TestRemoteAmsProtocolDataUnit::new(&petition_envelope(ControlCode::PetitionAssertion, &declaration_petition_specification(2)), &[]);
        let mut buffer = [0u8; 256];

        assert_eq!(block_on(async_remote_ams_gateway.declare()), Ok(()));

        async_remote_ams_gateway.lower_mut().push(&declaration.buffer[..declaration.length], FIRST_NEIGHBOR);

        assert_eq!(block_on(async_remote_ams_gateway.transport_indication(&mut buffer)), Ok(()));
        assert_eq!(async_remote_ams_gateway.module().assert_subscription_requests[1].unwrap().subject_number, -2);

        async_remote_ams_gateway.lower_mut().receive_failing = true;

        assert_eq!(block_on(async_remote_ams_gateway.transport_indication(&mut buffer)), Err(AsyncRemoteAmsGatewayError::LowerError(TestIoError::Rejected)));
    }

    #[test]
    fn applies_each_input() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut async_remote_ams_gateway = async_remote_ams_gateway(&mut remote_ams_pools);
        let subscription_specification = SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 0 };
        let petition = TestRemoteAmsProtocolDataUnit::new(&petition_envelope(ControlCode::PetitionAssertion, &subscription_specification), &[]);
        let message_indication = MessageIndication::new(1, 0, 2, 5, 8, 0, 2, Some(&[0xABu8, 0xCD][..]), None).unwrap();
        let mut buffer = [0u8; 256];

        assert_eq!(block_on(async_remote_ams_gateway.input(RemoteAmsGatewayInput::<u32, &[u8]>::Declare)), Ok(()));
        assert_eq!(block_on(async_remote_ams_gateway.input(RemoteAmsGatewayInput::<u32, &[u8]>::RegisterIndication(RegisterIndication::new(2, 0, 3)))), Ok(()));

        async_remote_ams_gateway.lower_mut().push(&petition.buffer[..petition.length], FIRST_NEIGHBOR);

        assert_eq!(block_on(async_remote_ams_gateway.transport_indication(&mut buffer)), Ok(()));
        assert_eq!(block_on(async_remote_ams_gateway.input(RemoteAmsGatewayInput::MessageIndication(message_indication))), Ok(()));
        assert_eq!(async_remote_ams_gateway.lower().sent.count(), 3);
        assert_eq!(async_remote_ams_gateway.lower().sent.message(2).destination, FIRST_NEIGHBOR);
    }

    #[test]
    fn passes_through_remote_ams_gateway_errors() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut async_remote_ams_gateway = async_remote_ams_gateway(&mut remote_ams_pools);

        async_remote_ams_gateway.remote_ams_gateway_mut().outbox.length = async_remote_ams_gateway.remote_ams_gateway().outbox.buffer.len();

        assert_eq!(block_on(async_remote_ams_gateway.declare()), Err(AsyncRemoteAmsGatewayError::RemoteAmsGatewayError(RemoteAmsGatewayError::RemoteAmsProcedureError(RemoteAmsProcedureError::OutboxFull))));
    }

    #[test]
    fn passes_through_lower_and_module_errors() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut async_remote_ams_gateway = async_remote_ams_gateway(&mut remote_ams_pools);

        async_remote_ams_gateway.lower_mut().sent.failing = true;

        assert_eq!(block_on(async_remote_ams_gateway.declare()), Err(AsyncRemoteAmsGatewayError::LowerError(TestIoError::Rejected)));

        async_remote_ams_gateway.lower_mut().sent.failing = false;
        async_remote_ams_gateway.module_mut().failing = true;

        assert_eq!(block_on(async_remote_ams_gateway.declare()), Err(AsyncRemoteAmsGatewayError::ModuleError(TestIoError::Rejected)));
    }

    #[test]
    fn runs_until_input_error() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut async_remote_ams_gateway = async_remote_ams_gateway(&mut remote_ams_pools);
        let mut inputs = TestInputs::new(Some(RemoteAmsGatewayInput::Declare), false);
        let mut input_buffer = [0u8; 16];
        let mut transport_buffer = [0u8; 256];

        assert_eq!(block_on(async_remote_ams_gateway.run(&mut inputs, &mut input_buffer, &mut transport_buffer)), AsyncRemoteAmsGatewayError::InputError(TestIoError::Exhausted));
        assert_eq!(async_remote_ams_gateway.lower().sent.count(), 2);
    }

    #[test]
    fn runs_until_lower_error() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut async_remote_ams_gateway = async_remote_ams_gateway(&mut remote_ams_pools);
        let declaration = TestRemoteAmsProtocolDataUnit::new(&petition_envelope(ControlCode::PetitionAssertion, &declaration_petition_specification(2)), &[]);
        let mut inputs = TestInputs::new(Some(RemoteAmsGatewayInput::Declare), true);
        let mut input_buffer = [0u8; 16];
        let mut transport_buffer = [0u8; 256];

        async_remote_ams_gateway.lower_mut().pending_when_empty = false;
        async_remote_ams_gateway.lower_mut().push(&declaration.buffer[..declaration.length], FIRST_NEIGHBOR);

        assert_eq!(block_on(async_remote_ams_gateway.run(&mut inputs, &mut input_buffer, &mut transport_buffer)), AsyncRemoteAmsGatewayError::LowerError(TestIoError::Exhausted));
        assert_eq!(async_remote_ams_gateway.module().assert_subscription_requests[1].unwrap().subject_number, -2);
    }

    #[test]
    fn delivers_remote_ams_gateway_errors_while_running() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut async_remote_ams_gateway = async_remote_ams_gateway(&mut remote_ams_pools);
        let mut inputs = TestInputs::new(Some(RemoteAmsGatewayInput::Declare), false);
        let mut input_buffer = [0u8; 16];
        let mut transport_buffer = [0u8; 256];

        async_remote_ams_gateway.remote_ams_gateway_mut().outbox.length = async_remote_ams_gateway.remote_ams_gateway().outbox.buffer.len();

        assert_eq!(block_on(async_remote_ams_gateway.run(&mut inputs, &mut input_buffer, &mut transport_buffer)), AsyncRemoteAmsGatewayError::InputError(TestIoError::Exhausted));
        assert_eq!(async_remote_ams_gateway.module().provider_errors, 1);
    }

    #[test]
    fn exposes_accessors() {
        let mut remote_ams_pools = RemoteAmsPools::new();
        let mut async_remote_ams_gateway = async_remote_ams_gateway(&mut remote_ams_pools);

        async_remote_ams_gateway.remote_ams_gateway_mut().outbox.length = 1;
        async_remote_ams_gateway.lower_mut().sent.failing = true;
        async_remote_ams_gateway.module_mut().failing = true;

        assert_eq!(async_remote_ams_gateway.remote_ams_gateway().outbox.length, 1);
        assert!(async_remote_ams_gateway.lower().sent.failing);
        assert!(async_remote_ams_gateway.module().failing);
    }
}
