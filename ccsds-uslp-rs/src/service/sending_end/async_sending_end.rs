use ccsds_cop1_rs::function::Timer;
use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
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
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service::communications_operation_procedures_management_service::directive_request::DirectiveRequest;
use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
use crate::service::multiplexer_access_point_octet_stream_service::octet_stream_request::OctetStreamRequest;
use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
use crate::service::sending_end::SendingEndError;
use crate::service::sending_end::SendingEndOutput;
use crate::service::sending_end::sending_end::SendingEndOutputs;
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

type WrapperError<Security, Lower, User, InputError = core::convert::Infallible> = AsyncSendingEndError<<Security as ApplySecurity>::Error, <Lower as ErrorType>::Error, <User as ErrorType>::Error, InputError>;

/// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
pub struct AsyncSendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, Lower, User>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
{
    sending_end: SendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>,
    lower: Lower,
    user: User,
}

impl<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, Lower, User> AsyncSendingEnd<'p, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security, Lower, User>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    TimerImplementation: Timer,
    Security: ApplySecurity,
    Lower: for<'a> Deliver<&'a ChannelCodingRequest<'a>>,
    User: Deliver<CommunicationsOperationProcedureNotification<Parameters>>,
{
    /// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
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

    /// CCSDS 732.1-B-3 - 3.3.3.2.4 Effect on Receipt
    pub async fn multiplexer_access_point_packet_request<PacketBuffer: AsRef<[u8]>>(&mut self, multiplexer_access_point_packet_request: &MultiplexerAccessPointPacketRequest<PacketBuffer, Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.multiplexer_access_point_packet_request(multiplexer_access_point_packet_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 3.4.3.2.4 Effect On Receipt
    pub async fn virtual_channel_packet_request<PacketBuffer: AsRef<[u8]>>(&mut self, virtual_channel_packet_request: &VirtualChannelPacketRequest<PacketBuffer, Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.virtual_channel_packet_request(virtual_channel_packet_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 3.5.3.2.4 Effect on Receipt
    pub async fn multiplexer_access_point_access_request<MultiplexerAccessPointAccessServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, multiplexer_access_point_access_request: &MultiplexerAccessPointAccessRequest<MultiplexerAccessPointAccessServiceDataUnitBuffer, Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.multiplexer_access_point_access_request(multiplexer_access_point_access_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 3.6.4.2.4 Effect On Receipt
    pub async fn virtual_channel_access_request<VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<VirtualChannelAccessServiceDataUnitBuffer, Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.virtual_channel_access_request(virtual_channel_access_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 3.7.3.2.4 Effect on Receipt
    pub async fn octet_stream_request<OctetStreamDataBuffer: AsRef<[u8]>>(&mut self, octet_stream_request: &OctetStreamRequest<OctetStreamDataBuffer, Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.octet_stream_request(octet_stream_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 3.9.3.2.4 Effect on Receipt
    pub async fn virtual_channel_frame_request<UslpTransferFrameBuffer: AsRef<[u8]>>(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<UslpTransferFrameBuffer>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_channel_coding_request(self.sending_end.virtual_channel_frame_request(virtual_channel_frame_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 3.10.3.2.4 Effect on Receipt
    pub async fn master_channel_frame_request<UslpTransferFrameBuffer: AsRef<[u8]>>(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<UslpTransferFrameBuffer>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_channel_coding_request(self.sending_end.master_channel_frame_request(master_channel_frame_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 3.12.3.2.4 Effect on Receipt
    pub async fn directive_request(&mut self, directive_request: DirectiveRequest<Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.directive_request(directive_request), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 4.2.7.3 FOP Procedure
    pub async fn communications_link_control_word_report(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier, communications_link_control_word_report: CommunicationsLinkControlWordReport) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.communications_link_control_word_report(global_virtual_channel_identifier, communications_link_control_word_report), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 4.2.7.3 FOP Procedure
    pub async fn timer_expired(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<(), WrapperError<Security, Lower, User>> {
        Self::deliver_result(self.sending_end.timer_expired(global_virtual_channel_identifier), &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 4.1.4.3.4 Transfer Frame Data Zone
    pub async fn release(&mut self) -> Result<(), WrapperError<Security, Lower, User>> {
        let sending_end_outputs = self.sending_end.release();

        Self::deliver(sending_end_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
    pub async fn input<Buffer: AsRef<[u8]>>(&mut self, sending_end_input: SendingEndInput<'_, Buffer, Parameters>) -> Result<(), WrapperError<Security, Lower, User>> {
        self.apply(sending_end_input, &mut ReturnProviderErrors).await
    }

    /// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
    pub async fn run<Inputs>(&mut self, inputs: &mut Inputs, input_buffer: &mut [u8]) -> WrapperError<Security, Lower, User, Inputs::Error>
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

            if let Err(async_sending_end_error) = self.apply(sending_end_input, &mut deliver_provider_errors).await {
                return match async_sending_end_error {
                    AsyncSendingEndError::SendingEndError(sending_end_error) => AsyncSendingEndError::SendingEndError(sending_end_error),
                    AsyncSendingEndError::LowerError(lower_error) => AsyncSendingEndError::LowerError(lower_error),
                    AsyncSendingEndError::UserError(user_error) => AsyncSendingEndError::UserError(user_error),
                };
            }
        }
    }

    /// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
    async fn apply<Buffer: AsRef<[u8]>, Handler: HandleProviderError<SendingEndError<Security::Error>, User>>(&mut self, sending_end_input: SendingEndInput<'_, Buffer, Parameters>, provider_error_handler: &mut Handler) -> Result<(), WrapperError<Security, Lower, User>> {
        match sending_end_input {
            SendingEndInput::MultiplexerAccessPointPacketRequest(multiplexer_access_point_packet_request) => Self::deliver_result(self.sending_end.multiplexer_access_point_packet_request(&multiplexer_access_point_packet_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::VirtualChannelPacketRequest(virtual_channel_packet_request) => Self::deliver_result(self.sending_end.virtual_channel_packet_request(&virtual_channel_packet_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::MultiplexerAccessPointAccessRequest(multiplexer_access_point_access_request) => Self::deliver_result(self.sending_end.multiplexer_access_point_access_request(&multiplexer_access_point_access_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::VirtualChannelAccessRequest(virtual_channel_access_request) => Self::deliver_result(self.sending_end.virtual_channel_access_request(&virtual_channel_access_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::OctetStreamRequest(octet_stream_request) => Self::deliver_result(self.sending_end.octet_stream_request(&octet_stream_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::MasterChannelOperationalControlFieldRequest(master_channel_operational_control_field_request) => match self.sending_end.master_channel_operational_control_field_request(&master_channel_operational_control_field_request) {
                Ok(()) => Ok(()),
                Err(sending_end_error) => Self::reject(sending_end_error, &mut self.user, provider_error_handler).await,
            },
            SendingEndInput::VirtualChannelFrameRequest(virtual_channel_frame_request) => Self::deliver_channel_coding_request(self.sending_end.virtual_channel_frame_request(&virtual_channel_frame_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::MasterChannelFrameRequest(master_channel_frame_request) => Self::deliver_channel_coding_request(self.sending_end.master_channel_frame_request(&master_channel_frame_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::InsertRequest(insert_request) => match self.sending_end.insert_request(&insert_request) {
                Ok(()) => Ok(()),
                Err(sending_end_error) => Self::reject(sending_end_error, &mut self.user, provider_error_handler).await,
            },
            SendingEndInput::DirectiveRequest(directive_request) => Self::deliver_result(self.sending_end.directive_request(directive_request), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::CommunicationsLinkControlWordReport { global_virtual_channel_identifier, communications_link_control_word_report } => Self::deliver_result(self.sending_end.communications_link_control_word_report(&global_virtual_channel_identifier, communications_link_control_word_report), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::TimerExpired(global_virtual_channel_identifier) => Self::deliver_result(self.sending_end.timer_expired(&global_virtual_channel_identifier), &mut self.lower, &mut self.user, provider_error_handler).await,
            SendingEndInput::Release => Self::deliver(self.sending_end.release(), &mut self.lower, &mut self.user, provider_error_handler).await,
        }
    }

    /// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
    async fn deliver_result<Handler: HandleProviderError<SendingEndError<Security::Error>, User>>(result: Result<SendingEndOutputs<'_, '_, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, SendingEndError<Security::Error>>, lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), WrapperError<Security, Lower, User>> {
        match result {
            Ok(sending_end_outputs) => Self::deliver(sending_end_outputs, lower, user, provider_error_handler).await,
            Err(sending_end_error) => Self::reject(sending_end_error, user, provider_error_handler).await,
        }
    }

    /// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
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

    /// CCSDS 732.1-B-3 - 4.2 Protocol Procedures at the Sending End
    async fn reject<Handler: HandleProviderError<SendingEndError<Security::Error>, User>>(sending_end_error: SendingEndError<Security::Error>, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), WrapperError<Security, Lower, User>> {
        match provider_error_handler.handle(sending_end_error, user).await {
            Ok(_) => Ok(()),
            Err(unhandled_error) => Err(AsyncSendingEndError::from(unhandled_error)),
        }
    }

    /// CCSDS 232.1-B-2 - 3.2.3 FOP-1 Interface to Lower Procedures
    async fn deliver<Handler: HandleProviderError<SendingEndError<Security::Error>, User>>(mut sending_end_outputs: SendingEndOutputs<'_, '_, 'c, 'b, 'q, 's, Parameters, TimerImplementation, Security>, lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), WrapperError<Security, Lower, User>> {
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
    use ccsds_cop1_rs::service::communications_link_control_word_report::CommunicationsLinkControlWordReport;
    use ccsds_cop1_rs::service::directive_notification::NotificationType;
    use ccsds_cop1_rs::service::directive_request::DirectiveType;
    use ccsds_io_rs::test_support::block_on;

    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::test::space_packet;
    use crate::function::virtual_channel_generation_function::CommunicationsOperationProcedureNotification;
    use crate::service::ServiceType;
    use crate::service::async_test::TestChannelCoding;
    use crate::service::async_test::TestInputs;
    use crate::service::async_test::TestIoError;
    use crate::service::async_test::TestNotifications;
    use crate::service::communications_operation_procedures_management_service::async_notify_indication::AsyncNotifyIndication;
    use crate::service::communications_operation_procedures_management_service::directive_notify_indication::DirectiveNotifyIndication;
    use crate::service::communications_operation_procedures_management_service::directive_request::DirectiveRequest;
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::multiplexer_access_point_access_service::multiplexer_access_point_access_request::MultiplexerAccessPointAccessRequest;
    use crate::service::multiplexer_access_point_packet_service::multiplexer_access_point_packet_request::MultiplexerAccessPointPacketRequest;
    use crate::service::sending_end::AsyncSendingEndError;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::SendingEndInput;
    use crate::service::sending_end::async_sending_end::AsyncSendingEnd;
    use crate::service::sending_end::sending_end::test::octet_stream_request;
    use crate::service::sending_end::sending_end::test::virtual_channel_access_request;
    use crate::service::test::DIRECTIVE_IDENTIFIER;
    use crate::service::test::OTHER_SPACECRAFT_IDENTIFIER;
    use crate::service::test::SERVICE_DATA_UNIT_IDENTIFIER;
    use crate::service::test::TestParameters;
    use crate::service::test::externally_generated_transfer_frame;
    use crate::service::test::global_multiplexer_access_point_identifier;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    fn directive_request() -> DirectiveRequest<TestParameters> {
        DirectiveRequest { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3), directive_identifier: DIRECTIVE_IDENTIFIER, directive_type: DirectiveType::SetFopSlidingWindowWidth(4) }
    }

    fn positive_confirm_response_to_directive() -> CommunicationsOperationProcedureNotification<TestParameters> {
        CommunicationsOperationProcedureNotification::DirectiveNotifyIndication(DirectiveNotifyIndication { global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3), directive_identifier: DIRECTIVE_IDENTIFIER, notification_type: NotificationType::PositiveConfirmResponseToDirective })
    }

    fn communications_link_control_word_report() -> CommunicationsLinkControlWordReport {
        CommunicationsLinkControlWordReport { lockout_flag: false, wait_flag: false, retransmit_flag: false, farm_b_counter: 0, report_value: 1 }
    }

    #[test]
    fn delivers_the_transfer_frames_of_each_service_data_unit() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let multiplexer_access_point_packet = space_packet::<12>(0x11);
        let multiplexer_access_point_access_service_data_unit: [u8; 20] = core::array::from_fn(|index| index as u8 + 1);
        let virtual_channel_packet = space_packet::<10>(0x22);
        let virtual_channel_frame = externally_generated_transfer_frame::<14>([0xC1, 0x23, 0x40, 0x00, 0x00, 0x00, 0x81]);

        let multiplexer_access_point_packet_request = MultiplexerAccessPointPacketRequest { packet: &multiplexer_access_point_packet, global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 1), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, quality_of_service: ServiceType::Expedited };
        let multiplexer_access_point_access_request = MultiplexerAccessPointAccessRequest { multiplexer_access_point_access_service_data_unit: &multiplexer_access_point_access_service_data_unit, global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 2), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, quality_of_service: ServiceType::Expedited };
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: &virtual_channel_packet, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };
        let virtual_channel_frame_request = VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0) };

        assert_eq!(block_on(async_sending_end.multiplexer_access_point_packet_request(&multiplexer_access_point_packet_request)), Ok(()));
        assert_eq!(block_on(async_sending_end.multiplexer_access_point_access_request(&multiplexer_access_point_access_request)), Ok(()));
        assert_eq!(block_on(async_sending_end.octet_stream_request(&octet_stream_request(&[0xA1, 0xA2, 0xA3], ServiceType::Expedited))), Ok(()));
        assert_eq!(block_on(async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request)), Ok(()));
        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(3, &[9, 8, 7], ServiceType::SequenceControlled))), Ok(()));
        assert_eq!(block_on(async_sending_end.virtual_channel_frame_request(&virtual_channel_frame_request)), Ok(()));
        assert_eq!(block_on(async_sending_end.release()), Ok(()));
        assert_eq!(async_sending_end.lower().sent.count, 6);
    }

    #[test]
    fn delivers_communications_operation_procedure_notifications() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let global_virtual_channel_identifier = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3);

        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(3, &[1, 2], ServiceType::SequenceControlled))), Ok(()));
        assert_eq!(block_on(async_sending_end.timer_expired(&global_virtual_channel_identifier)), Ok(()));
        assert_eq!(block_on(async_sending_end.communications_link_control_word_report(&global_virtual_channel_identifier, communications_link_control_word_report())), Ok(()));
        assert_eq!(block_on(async_sending_end.directive_request(directive_request())), Ok(()));
        assert_eq!(async_sending_end.lower().sent.count, 2);
        assert!(async_sending_end.user().notifications.contains(&positive_confirm_response_to_directive()));
    }

    #[test]
    fn responds_with_a_reject_when_channel_coding_rejects() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());

        async_sending_end.lower_mut().capacity = 0;

        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(3, &[1, 2], ServiceType::Expedited))), Ok(()));
        assert!(async_sending_end.user().notifications.contains(&CommunicationsOperationProcedureNotification::AsyncNotifyIndication(AsyncNotifyIndication {
            global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3),
            notification_type: AsynchronousNotificationType::Alert(ReasonCode::LowerLayerInterface),
        })));
    }

    #[test]
    fn returns_sending_end_lower_and_user_errors() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let data = [1u8, 2, 3, 4];
        let virtual_channel_frame = externally_generated_transfer_frame::<14>([0xC1, 0x23, 0x40, 0x00, 0x00, 0x00, 0x81]);
        let virtual_channel_frame_request = VirtualChannelFrameRequest { frame: &virtual_channel_frame[..], global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0) };
        let master_channel_operational_control_field_request = MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &data[..], global_virtual_channel_identifier: global_virtual_channel_identifier(OTHER_SPACECRAFT_IDENTIFIER, 1) };
        let insert_request = InsertRequest { insert_service_data_unit: &data[..], physical_channel_name: "other" };

        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(2, &data, ServiceType::Expedited))), Err(AsyncSendingEndError::SendingEndError(SendingEndError::UnmanagedServiceAccessPoint)));
        assert_eq!(block_on(async_sending_end.timer_expired(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0))), Err(AsyncSendingEndError::SendingEndError(SendingEndError::UnmanagedServiceAccessPoint)));
        assert_eq!(block_on(async_sending_end.input(SendingEndInput::<&[u8], TestParameters>::MasterChannelOperationalControlFieldRequest(master_channel_operational_control_field_request))), Err(AsyncSendingEndError::SendingEndError(SendingEndError::UnmanagedServiceAccessPoint)));
        assert_eq!(block_on(async_sending_end.input(SendingEndInput::<&[u8], TestParameters>::InsertRequest(insert_request))), Err(AsyncSendingEndError::SendingEndError(SendingEndError::UnmanagedServiceAccessPoint)));

        async_sending_end.lower_mut().capacity = 0;

        assert_eq!(block_on(async_sending_end.virtual_channel_frame_request(&virtual_channel_frame_request)), Err(AsyncSendingEndError::LowerError(TestIoError::Rejected)));

        async_sending_end.user_mut().failing = true;

        assert_eq!(block_on(async_sending_end.directive_request(directive_request())), Err(AsyncSendingEndError::UserError(TestIoError::Rejected)));
    }

    #[test]
    fn input_applies_each_input() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let packet = space_packet::<12>(0x11);
        let service_data_unit = [1u8; 20];
        let virtual_channel_frame = externally_generated_transfer_frame::<14>([0xC1, 0x23, 0x40, 0x00, 0x00, 0x00, 0x81]);
        let global_virtual_channel_identifier_3 = global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3);

        let sending_end_inputs: [SendingEndInput<'_, &[u8], TestParameters>; 10] = [
            SendingEndInput::MultiplexerAccessPointPacketRequest(MultiplexerAccessPointPacketRequest { packet: &packet, global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 1), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, quality_of_service: ServiceType::Expedited }),
            SendingEndInput::MultiplexerAccessPointAccessRequest(MultiplexerAccessPointAccessRequest { multiplexer_access_point_access_service_data_unit: &service_data_unit, global_multiplexer_access_point_identifier: global_multiplexer_access_point_identifier(SPACECRAFT_IDENTIFIER, 1, 2), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, quality_of_service: ServiceType::Expedited }),
            SendingEndInput::OctetStreamRequest(octet_stream_request(&[0xA1, 0xA2], ServiceType::Expedited)),
            SendingEndInput::VirtualChannelPacketRequest(VirtualChannelPacketRequest { packet: &packet[..10], global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited }),
            SendingEndInput::VirtualChannelAccessRequest(virtual_channel_access_request(3, &[1, 2], ServiceType::SequenceControlled)),
            SendingEndInput::VirtualChannelFrameRequest(VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0) }),
            SendingEndInput::TimerExpired(global_virtual_channel_identifier_3),
            SendingEndInput::CommunicationsLinkControlWordReport { global_virtual_channel_identifier: global_virtual_channel_identifier_3, communications_link_control_word_report: communications_link_control_word_report() },
            SendingEndInput::DirectiveRequest(directive_request()),
            SendingEndInput::Release,
        ];

        for sending_end_input in sending_end_inputs {
            assert_eq!(block_on(async_sending_end.input(sending_end_input)), Ok(()));
        }

        assert_eq!(async_sending_end.lower().sent.count, 7);
        assert!(async_sending_end.user().notifications.contains(&positive_confirm_response_to_directive()));
    }

    #[test]
    fn run_returns_the_input_error() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let mut inputs = TestInputs::new([Some(SendingEndInput::VirtualChannelAccessRequest(virtual_channel_access_request(3, &[1, 2], ServiceType::SequenceControlled))), Some(SendingEndInput::TimerExpired(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3))), None, None], false);
        let mut input_buffer = [0u8; 64];

        assert_eq!(block_on(async_sending_end.run(&mut inputs, &mut input_buffer)), AsyncSendingEndError::InputError(TestIoError::Exhausted));
        assert_eq!(async_sending_end.lower().sent.count, 2);
    }

    #[test]
    fn run_delivers_the_sending_end_error_and_continues() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let mut inputs = TestInputs::new([Some(SendingEndInput::TimerExpired(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0))), Some(SendingEndInput::VirtualChannelAccessRequest(virtual_channel_access_request(3, &[1, 2], ServiceType::SequenceControlled))), None, None], false);
        let mut input_buffer = [0u8; 64];

        assert_eq!(block_on(async_sending_end.run(&mut inputs, &mut input_buffer)), AsyncSendingEndError::InputError(TestIoError::Exhausted));
        assert_eq!(async_sending_end.user().provider_errors, 1);
        assert_eq!(async_sending_end.lower().sent.count, 1);
    }

    #[test]
    fn run_returns_the_user_error_when_the_sending_end_error_is_rejected() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());
        let mut inputs = TestInputs::new([Some(SendingEndInput::TimerExpired(global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 0))), None, None, None], true);
        let mut input_buffer = [0u8; 64];

        async_sending_end.user_mut().failing = true;

        assert_eq!(block_on(async_sending_end.run(&mut inputs, &mut input_buffer)), AsyncSendingEndError::UserError(TestIoError::Rejected));
    }

    #[test]
    fn exposes_the_sending_end_lower_and_user() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new(), TestNotifications::new());

        async_sending_end.sending_end_mut().master_channel_multiplexing_function = None;
        async_sending_end.lower_mut().capacity = 4;
        async_sending_end.user_mut().failing = true;

        assert!(async_sending_end.sending_end().master_channel_multiplexing_function.is_none());
        assert_eq!(async_sending_end.lower().capacity, 4);
        assert!(async_sending_end.user().failing);
    }
}
