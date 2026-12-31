use ccsds_cop1_rs::function::Timer;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::provider_error::DeliverProviderErrors;
use ccsds_io_rs::provider_error::HandleProviderError;
use ccsds_io_rs::provider_error::Polling;
use ccsds_io_rs::provider_error::ReturnProviderErrors;
use ccsds_io_rs::receive::Receive;

pub use crate::service::sending_end::AsyncSendingEndError;
pub use crate::service::sending_end::SendingEndInput;
pub use crate::service::sending_end::sending_end::SendingEnd;

use crate::function::ApplySecurity;
use crate::function::ChannelCodingRequest;
use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;
use crate::service::TcSpaceDataLinkProtocolParameters;
use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
use crate::service::sending_end::SendingEndError;
use crate::service::sending_end::SendingEndOutput;
use crate::service::sending_end::sending_end::SendingEndOutputs;
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

type WrapperError<Security, Lower, User, InputError = core::convert::Infallible> = AsyncSendingEndError<<Security as ApplySecurity>::Error, <Lower as ErrorType>::Error, <User as ErrorType>::Error, InputError>;

/// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
pub struct AsyncSendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, Lower, User>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
{
    sending_end: SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>,
    lower: Lower,
    user: User,
}

impl<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, Lower, User> AsyncSendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, Lower, User>
where
    Parameters: TcSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    Lower: for<'a> Deliver<&'a ChannelCodingRequest<'a>>,
    User: Deliver<CommunicationsOperationProcedureNotification<Parameters>>,
{
    /// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
    pub fn new(sending_end: SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, lower: Lower, user: User) -> Self {
        Self { sending_end, lower, user }
    }

    pub fn sending_end(&self) -> &SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security> {
        &self.sending_end
    }

    pub fn sending_end_mut(&mut self) -> &mut SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security> {
        &mut self.sending_end
    }

    pub fn lower(&self) -> &Lower {
        &self.lower
    }

    pub fn lower_mut(&mut self) -> &mut Lower {
        &mut self.lower
    }

    pub fn user(&self) -> &User {
        &self.user
    }

    pub fn user_mut(&mut self) -> &mut User {
        &mut self.user
    }

    /// CCSDS 232.0-B-4 - 3.3.3.2.4 Effect On Receipt
    pub async fn multiplexer_access_point_packet_request<PacketBuffer: AsRef<[u8]>>(&mut self, multiplexer_access_point_packet_request: &MultiplexerAccessPointPacketRequest<PacketBuffer, Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.multiplexer_access_point_packet_request(multiplexer_access_point_packet_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 232.0-B-4 - 3.4.3.2.4 Effect On Receipt
    pub async fn virtual_channel_packet_request<PacketBuffer: AsRef<[u8]>>(&mut self, virtual_channel_packet_request: &VirtualChannelPacketRequest<PacketBuffer, Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.virtual_channel_packet_request(virtual_channel_packet_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 232.0-B-4 - 3.5.3.2.4 Effect On Receipt
    pub async fn multiplexer_access_point_access_request<MultiplexerAccessPointServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, multiplexer_access_point_access_request: &MultiplexerAccessPointAccessRequest<MultiplexerAccessPointServiceDataUnitBuffer, Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.multiplexer_access_point_access_request(multiplexer_access_point_access_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 232.0-B-4 - 3.6.3.2.4 Effect On Receipt
    pub async fn virtual_channel_access_request<VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<VirtualChannelAccessServiceDataUnitBuffer, Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.virtual_channel_access_request(virtual_channel_access_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 232.0-B-4 - 3.7.3.2.4 Effect On Receipt
    pub async fn virtual_channel_frame_request<TcTransferFrameBuffer: AsRef<[u8]>>(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<TcTransferFrameBuffer>, transfer_frame_buffer: &mut [u8]) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_channel_coding_request(self.sending_end.virtual_channel_frame_request(virtual_channel_frame_request, transfer_frame_buffer), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 232.0-B-4 - 3.8.3.2.4 Effect On Receipt
    pub async fn master_channel_frame_request<TcTransferFrameBuffer: AsRef<[u8]>>(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<TcTransferFrameBuffer>, transfer_frame_buffer: &mut [u8]) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_channel_coding_request(self.sending_end.master_channel_frame_request(master_channel_frame_request, transfer_frame_buffer), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 232.0-B-4 - 3.9.3.2.4 Effect On Receipt
    pub async fn directive_request(&mut self, directive_request: DirectiveRequest<Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.directive_request(directive_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    pub async fn communications_link_control_word_arrived(&mut self, master_channel_identifier: MasterChannelIdentifier, communications_link_control_word: &[u8]) -> Result<(), WrapperError<Security, Lower, User>> {
        let sending_end_outputs = self.sending_end.communications_link_control_word_arrived(master_channel_identifier, communications_link_control_word);

        Self::deliver(sending_end_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 232.0-B-4 - 4.3.5.3 FOP-1 Procedure
    pub async fn timer_expired(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.timer_expired(global_virtual_channel_identifier), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
    pub async fn input<Buffer: AsRef<[u8]>>(&mut self, sending_end_input: SendingEndInput<'_, Buffer, Parameters>, transfer_frame_buffer: &mut [u8]) -> Result<(), WrapperError<Security, Lower, User>> {
        self.apply(sending_end_input, transfer_frame_buffer, &mut ReturnProviderErrors).await
    }

    /// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
    pub async fn run<Inputs>(&mut self, inputs: &mut Inputs, input_buffer: &mut [u8], transfer_frame_buffer: &mut [u8]) -> WrapperError<Security, Lower, User, Inputs::Error>
    where
        Inputs: for<'i> Receive<Item<'i> = SendingEndInput<'i, &'i [u8], Parameters>>,
        User: Deliver<SendingEndError<Security::Error>>,
    {
        loop {
            let mut deliver_provider_errors = DeliverProviderErrors::new();

            let sending_end_input = {
                match inputs.receive(&mut *input_buffer).await {
                    Ok(sending_end_input) => sending_end_input,
                    Err(input_error) => return AsyncSendingEndError::InputError(input_error),
                }
            };

            if let Err(async_sending_end_error) = self.apply(sending_end_input, &mut *transfer_frame_buffer, &mut deliver_provider_errors).await {
                return match async_sending_end_error {
                    AsyncSendingEndError::SendingEndError(sending_end_error) => AsyncSendingEndError::SendingEndError(sending_end_error),
                    AsyncSendingEndError::LowerError(lower_error) => AsyncSendingEndError::LowerError(lower_error),
                    AsyncSendingEndError::UserError(user_error) => AsyncSendingEndError::UserError(user_error),
                };
            }
        }
    }

    /// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
    async fn apply<Buffer: AsRef<[u8]>, Handler: HandleProviderError<SendingEndError<Security::Error>, User>>(&mut self, sending_end_input: SendingEndInput<'_, Buffer, Parameters>, transfer_frame_buffer: &mut [u8], provider_error_handler: &mut Handler) -> Result<(), WrapperError<Security, Lower, User>> {
        match sending_end_input {
            SendingEndInput::MultiplexerAccessPointPacketRequest(multiplexer_access_point_packet_request) => Self::deliver_result(self.sending_end.multiplexer_access_point_packet_request(&multiplexer_access_point_packet_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::VirtualChannelPacketRequest(virtual_channel_packet_request) => Self::deliver_result(self.sending_end.virtual_channel_packet_request(&virtual_channel_packet_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::MultiplexerAccessPointAccessRequest(multiplexer_access_point_access_request) => Self::deliver_result(self.sending_end.multiplexer_access_point_access_request(&multiplexer_access_point_access_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::VirtualChannelAccessRequest(virtual_channel_access_request) => Self::deliver_result(self.sending_end.virtual_channel_access_request(&virtual_channel_access_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::VirtualChannelFrameRequest(virtual_channel_frame_request) => Self::deliver_channel_coding_request(self.sending_end.virtual_channel_frame_request(&virtual_channel_frame_request, transfer_frame_buffer), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::MasterChannelFrameRequest(master_channel_frame_request) => Self::deliver_channel_coding_request(self.sending_end.master_channel_frame_request(&master_channel_frame_request, transfer_frame_buffer), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::DirectiveRequest(directive_request) => Self::deliver_result(self.sending_end.directive_request(directive_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::CommunicationsLinkControlWordArrived { master_channel_identifier, communications_link_control_word } => Self::deliver(self.sending_end.communications_link_control_word_arrived(master_channel_identifier, communications_link_control_word), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::TimerExpired(global_virtual_channel_identifier) => Self::deliver_result(self.sending_end.timer_expired(&global_virtual_channel_identifier), &mut self.lower, &mut self.user, provider_error_handler).await,
        }
    }

    /// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
    async fn deliver_result<Handler: HandleProviderError<SendingEndError<Security::Error>, User>>(result: Result<SendingEndOutputs<'_, '_, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, SendingEndError<Security::Error>>, lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), WrapperError<Security, Lower, User>> {
        match result {
            Ok(sending_end_outputs) => Self::deliver(sending_end_outputs, lower, user, provider_error_handler).await,
            Err(sending_end_error) => Self::reject(sending_end_error, user, provider_error_handler).await,
        }
    }

    /// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
    async fn deliver_channel_coding_request<Handler: HandleProviderError<SendingEndError<Security::Error>, User>>(result: Result<ChannelCodingRequest<'_>, SendingEndError<Security::Error>>, lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), WrapperError<Security, Lower, User>> {
        let channel_coding_request = match result {
            Ok(channel_coding_request) => channel_coding_request,
            Err(sending_end_error) => return Self::reject(sending_end_error, user, provider_error_handler).await,
        };

        match lower.deliver(&channel_coding_request).await {
            Ok(()) => Ok(()),
            Err(lower_error) => Err(AsyncSendingEndError::LowerError(lower_error)),
        }
    }

    /// CCSDS 232.0-B-4 - 4.3 Protocol Procedures at the Sending End
    async fn reject<Handler: HandleProviderError<SendingEndError<Security::Error>, User>>(sending_end_error: SendingEndError<Security::Error>, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), WrapperError<Security, Lower, User>> {
        match provider_error_handler.handle(sending_end_error, user).await {
            Ok(_) => Ok(()),
            Err(unhandled_error) => Err(AsyncSendingEndError::from(unhandled_error)),
        }
    }

    /// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
    async fn deliver<Handler: HandleProviderError<SendingEndError<Security::Error>, User>>(mut sending_end_outputs: SendingEndOutputs<'_, '_, 'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), WrapperError<Security, Lower, User>> {
        loop {
            let accepted = match sending_end_outputs.poll() {
                Ok(Some(SendingEndOutput::ChannelCodingRequest(channel_coding_request))) => lower.deliver(&channel_coding_request).await.is_ok(),
                Ok(Some(SendingEndOutput::CommunicationsOperationProcedureNotification(communications_operation_procedure_notification))) => {
                    if let Err(user_error) = user.deliver(communications_operation_procedure_notification).await {
                        return Err(AsyncSendingEndError::UserError(user_error));
                    }

                    continue;
                },
                Ok(None) => return Ok(()),
                Err(sending_end_error) => match provider_error_handler.handle(sending_end_error, user).await {
                    Ok(Polling::Continue) => continue,
                    Ok(Polling::Stop) => return Ok(()),
                    Err(unhandled_error) => return Err(AsyncSendingEndError::from(unhandled_error)),
                },
            };

            if let Err(sending_end_error) = sending_end_outputs.response(accepted) {
                match provider_error_handler.handle(sending_end_error, user).await {
                    Ok(Polling::Continue) => {},
                    Ok(Polling::Stop) => return Ok(()),
                    Err(unhandled_error) => return Err(AsyncSendingEndError::from(unhandled_error)),
                }
            }
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_cop1_rs::service::asynchronous_notification::NotificationType as AsynchronousNotificationType;
    use ccsds_cop1_rs::service::asynchronous_notification::ReasonCode;
    use ccsds_cop1_rs::service::directive_notification::NotificationType as DirectiveNotificationType;
    use ccsds_cop1_rs::service::directive_request::DirectiveType;
    use ccsds_cop1_rs::service::transfer_notification::NotificationType as TransferNotificationType;
    use ccsds_io_rs::test_support::block_on;

    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS;
    use crate::function::test::space_packet;
    use crate::function::test::transfer_frame;
    use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
    use crate::function::virtual_channel_generation_function::FrameDataUnitNotifyIndication;
    use crate::service::ServiceType;
    use crate::service::async_test::TestChannelCoding;
    use crate::service::async_test::TestInputs;
    use crate::service::async_test::TestIoError;
    use crate::service::async_test::TestNotifications;
    use crate::service::communications_operation_procedure_management_service::async_notify_indication::AsyncNotifyIndication;
    use crate::service::communications_operation_procedure_management_service::directive_notify_indication::DirectiveNotifyIndication;
    use crate::service::communications_operation_procedure_management_service::directive_request::DirectiveRequest;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::sending_end::AsyncSendingEndError;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::SendingEndInput;
    use crate::service::sending_end::async_sending_end::AsyncSendingEnd;
    use crate::service::sending_end::sending_end::test::communications_link_control_word;
    use crate::service::test::DIRECTIVE_IDENTIFIER;
    use crate::service::test::SERVICE_DATA_UNIT_IDENTIFIER;
    use crate::service::test::TestParameters;
    use crate::service::test::fixture;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    fn virtual_channel_access_request(virtual_channel_identifier: u8, data: &[u8], service_type: ServiceType) -> VirtualChannelAccessRequest<&[u8], TestParameters> {
        VirtualChannelAccessRequest {
            virtual_channel_access_service_data_unit: data,
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, virtual_channel_identifier),
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type,
        }
    }

    fn directive_request() -> DirectiveRequest<TestParameters> {
        DirectiveRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), directive_identifier: DIRECTIVE_IDENTIFIER, directive_type: DirectiveType::SetFopSlidingWindowWidth(4) }
    }

    fn positive_confirm_response_to_directive() -> CommunicationsOperationProcedureNotification<TestParameters> {
        CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(DirectiveNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), directive_identifier: DIRECTIVE_IDENTIFIER, notification_type: DirectiveNotificationType::PositiveConfirmResponseToDirective })
    }

    #[test]
    fn delivers_the_transfer_frames_of_each_service_data_unit() {
        let master_channel_frame_service_access_points = [global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2).master_channel_identifier];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let multiplexer_access_point_packet = space_packet::<12>(0x11);
        let multiplexer_access_point_service_data_unit = [1u8; 20];
        let virtual_channel_packet = space_packet::<10>(0x22);
        let virtual_channel_access_service_data_unit = [9u8, 8, 7];
        let virtual_channel_frame = transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 4, true);
        let master_channel_frame = transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 2, true);
        let mut transfer_frame_buffer = [0u8; 1024];

        let multiplexer_access_point_packet_request = MultiplexerAccessPointPacketRequest::<_, TestParameters> {
            packet: &multiplexer_access_point_packet,
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1),
            multiplexer_access_point_identifier: VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS[0],
            packet_version_number: 0,
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type: ServiceType::Expedited,
        };

        let multiplexer_access_point_access_request = MultiplexerAccessPointAccessRequest {
            multiplexer_access_point_service_data_unit: &multiplexer_access_point_service_data_unit,
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1),
            multiplexer_access_point_identifier: VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS[1],
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type: ServiceType::Expedited,
        };

        let virtual_channel_packet_request = VirtualChannelPacketRequest {
            packet: &virtual_channel_packet,
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2),
            packet_version_number: 0,
            service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER,
            service_type: ServiceType::Expedited,
        };

        let virtual_channel_frame_request = VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4) };
        let master_channel_frame_request = MasterChannelFrameRequest { frame: &master_channel_frame, master_channel_identifier: master_channel_frame_service_access_points[0] };

        assert_eq!(block_on(async_sending_end.multiplexer_access_point_packet_request(&multiplexer_access_point_packet_request)), Ok(()));
        assert_eq!(async_sending_end.lower().sent.count, 1);
        assert_eq!(block_on(async_sending_end.multiplexer_access_point_access_request(&multiplexer_access_point_access_request)), Ok(()));
        assert_eq!(async_sending_end.lower().sent.count, 3);
        assert_eq!(block_on(async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request)), Ok(()));
        assert_eq!(async_sending_end.lower().sent.count, 4);
        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(3, &virtual_channel_access_service_data_unit, ServiceType::Expedited))), Ok(()));
        assert_eq!(async_sending_end.lower().sent.count, 5);
        assert_eq!(block_on(async_sending_end.virtual_channel_frame_request(&virtual_channel_frame_request, &mut transfer_frame_buffer)), Ok(()));
        assert_eq!(async_sending_end.lower().sent.count, 6);
        assert_eq!(block_on(async_sending_end.master_channel_frame_request(&master_channel_frame_request, &mut transfer_frame_buffer)), Ok(()));
        assert_eq!(async_sending_end.lower().sent.count, 7);
    }

    #[test]
    fn delivers_communications_operation_procedure_notifications() {
        let master_channel_frame_service_access_points = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let data = [1u8, 2];
        let global_virtual_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4);
        let communications_link_control_word = communications_link_control_word(4, 1);

        assert_eq!(block_on(async_sending_end.directive_request(directive_request())), Ok(()));
        assert!(async_sending_end.user().notifications.contains(&positive_confirm_response_to_directive()));
        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(4, &data, ServiceType::SequenceControlled))), Ok(()));
        assert_eq!(block_on(async_sending_end.timer_expired(&global_virtual_channel_identifier)), Ok(()));
        assert_eq!(async_sending_end.lower().sent.count, 2);
        assert_eq!(block_on(async_sending_end.communications_link_control_word_arrived(global_virtual_channel_identifier.master_channel_identifier, &communications_link_control_word)), Ok(()));
        assert!(async_sending_end.user().notifications.contains(&CommunicationsOperationProcedureNotification::FrameDataUnitNotifyIndication(FrameDataUnitNotifyIndication {
            global_virtual_channel_identifier,
            multiplexer_access_point_identifier: None,
            service_data_unit_identifier: Some(SERVICE_DATA_UNIT_IDENTIFIER),
            service_type: ServiceType::SequenceControlled,
            notification_type: TransferNotificationType::PositiveConfirmResponseToRequestToTransferFrameDataUnit,
        })));
    }

    #[test]
    fn responds_with_a_reject_when_channel_coding_rejects() {
        let master_channel_frame_service_access_points = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let data = [1u8, 2];

        async_sending_end.lower_mut().capacity = 0;

        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(4, &data, ServiceType::SequenceControlled))), Ok(()));
        assert!(async_sending_end.user().notifications.contains(&CommunicationsOperationProcedureNotification::AsyncNotifyIndication(AsyncNotifyIndication {
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4),
            notification_type: AsynchronousNotificationType::Alert(ReasonCode::LowerLayerInterface),
        })));
    }

    #[test]
    fn returns_sending_end_lower_and_user_errors() {
        let master_channel_frame_service_access_points = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let data = [1u8, 2];
        let virtual_channel_frame = transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 4, true);
        let virtual_channel_frame_request = VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4) };
        let mut transfer_frame_buffer = [0u8; 1024];

        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(5, &data, ServiceType::Expedited))), Err(AsyncSendingEndError::SendingEndError(SendingEndError::UnmanagedServiceAccessPoint)));
        assert_eq!(block_on(async_sending_end.timer_expired(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 5))), Err(AsyncSendingEndError::SendingEndError(SendingEndError::UnmanagedServiceAccessPoint)));
        assert_eq!(block_on(async_sending_end.virtual_channel_frame_request(&virtual_channel_frame_request, &mut [])), Err(AsyncSendingEndError::SendingEndError(SendingEndError::TransferFrameBufferTooSmall)));

        async_sending_end.lower_mut().capacity = 0;

        assert_eq!(block_on(async_sending_end.virtual_channel_frame_request(&virtual_channel_frame_request, &mut transfer_frame_buffer)), Err(AsyncSendingEndError::LowerError(TestIoError::Rejected)));

        async_sending_end.user_mut().failing = true;

        assert_eq!(block_on(async_sending_end.directive_request(directive_request())), Err(AsyncSendingEndError::UserError(TestIoError::Rejected)));
    }

    #[test]
    fn input_applies_each_input() {
        let master_channel_frame_service_access_points = [global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2).master_channel_identifier];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let packet = space_packet::<12>(0x11);
        let service_data_unit = [1u8; 20];
        let data = [1u8, 2];
        let virtual_channel_frame = transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 4, true);
        let master_channel_frame = transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 2, true);
        let global_virtual_channel_identifier_4 = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4);
        let communications_link_control_word = communications_link_control_word(4, 1);
        let mut transfer_frame_buffer = [0u8; 1024];

        let sending_end_inputs: [SendingEndInput<'_, &[u8], TestParameters>; 9] = [
            SendingEndInput::MultiplexerAccessPointPacketRequest(MultiplexerAccessPointPacketRequest { packet: &packet, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), multiplexer_access_point_identifier: VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS[0], packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited }),
            SendingEndInput::VirtualChannelPacketRequest(VirtualChannelPacketRequest { packet: &packet[..10], global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited }),
            SendingEndInput::MultiplexerAccessPointAccessRequest(MultiplexerAccessPointAccessRequest { multiplexer_access_point_service_data_unit: &service_data_unit, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 1), multiplexer_access_point_identifier: VALID_MULTIPLEXER_ACCESS_POINT_IDENTIFIERS[1], service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited }),
            SendingEndInput::VirtualChannelAccessRequest(virtual_channel_access_request(4, &data, ServiceType::SequenceControlled)),
            SendingEndInput::VirtualChannelFrameRequest(VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier_4 }),
            SendingEndInput::MasterChannelFrameRequest(MasterChannelFrameRequest { frame: &master_channel_frame, master_channel_identifier: master_channel_frame_service_access_points[0] }),
            SendingEndInput::DirectiveRequest(directive_request()),
            SendingEndInput::TimerExpired(global_virtual_channel_identifier_4),
            SendingEndInput::CommunicationsLinkControlWordArrived { master_channel_identifier: global_virtual_channel_identifier_4.master_channel_identifier, communications_link_control_word: &communications_link_control_word },
        ];

        for sending_end_input in sending_end_inputs {
            assert_eq!(block_on(async_sending_end.input(sending_end_input, &mut transfer_frame_buffer)), Ok(()));
        }

        assert!(async_sending_end.lower().sent.count >= 8);
        assert!(async_sending_end.user().notifications.contains(&positive_confirm_response_to_directive()));
    }

    #[test]
    fn run_returns_the_input_error() {
        let master_channel_frame_service_access_points = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let mut inputs = TestInputs::new([Some(SendingEndInput::VirtualChannelAccessRequest(virtual_channel_access_request(4, &[1, 2], ServiceType::SequenceControlled))), Some(SendingEndInput::TimerExpired(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 4))), None, None], false);
        let mut input_buffer = [0u8; 64];
        let mut transfer_frame_buffer = [0u8; 1024];

        assert_eq!(block_on(async_sending_end.run(&mut inputs, &mut input_buffer, &mut transfer_frame_buffer)), AsyncSendingEndError::InputError(TestIoError::Exhausted));
        assert_eq!(async_sending_end.lower().sent.count, 2);
    }

    #[test]
    fn run_delivers_the_sending_end_error_and_continues() {
        let master_channel_frame_service_access_points = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let mut inputs = TestInputs::new([Some(SendingEndInput::TimerExpired(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 5))), Some(SendingEndInput::VirtualChannelAccessRequest(virtual_channel_access_request(4, &[1, 2], ServiceType::SequenceControlled))), None, None], false);
        let mut input_buffer = [0u8; 64];
        let mut transfer_frame_buffer = [0u8; 1024];

        assert_eq!(block_on(async_sending_end.run(&mut inputs, &mut input_buffer, &mut transfer_frame_buffer)), AsyncSendingEndError::InputError(TestIoError::Exhausted));
        assert_eq!(async_sending_end.user().provider_errors, 1);
        assert_eq!(async_sending_end.lower().sent.count, 1);
    }

    #[test]
    fn run_returns_the_user_error_when_the_sending_end_error_is_rejected() {
        let master_channel_frame_service_access_points = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let mut inputs = TestInputs::new([Some(SendingEndInput::TimerExpired(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 5))), None, None, None], true);
        let mut input_buffer = [0u8; 64];
        let mut transfer_frame_buffer = [0u8; 1024];

        async_sending_end.user_mut().failing = true;

        assert_eq!(block_on(async_sending_end.run(&mut inputs, &mut input_buffer, &mut transfer_frame_buffer)), AsyncSendingEndError::UserError(TestIoError::Rejected));
    }

    #[test]
    fn exposes_the_sending_end_lower_and_user() {
        let master_channel_frame_service_access_points = [];

        fixture!(sending_end, _receiving_end, &master_channel_frame_service_access_points);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());

        async_sending_end.sending_end_mut().master_channel_multiplexing_function = None;
        async_sending_end.lower_mut().capacity = 4;
        async_sending_end.user_mut().failing = true;

        assert!(async_sending_end.sending_end().master_channel_multiplexing_function.is_none());
        assert_eq!(async_sending_end.lower().capacity, 4);
        assert!(async_sending_end.user().failing);
    }
}
