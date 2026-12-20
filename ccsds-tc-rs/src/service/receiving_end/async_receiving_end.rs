use ccsds_cop1_rs::service::CommunicationsOperationProcedureParameters;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::receive::Receive;

pub use crate::service::receiving_end::AsyncReceivingEndError;
pub use crate::service::receiving_end::receiving_end::ReceivingEnd;

use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::receiving_end::Indication;

type WrapperError<Security, Lower, User> = AsyncReceivingEndError<<Security as ProcessSecurity>::Error, <Lower as ErrorType>::Error, <User as ErrorType>::Error>;

/// CCSDS 232.0-B-4 - 4.4 Protocol Procedures at the Receiving End
pub struct AsyncReceivingEnd<'p, 'c, 'b, FarmParameters, Security, Length, Lower, User>
where
    FarmParameters: CommunicationsOperationProcedureParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier>,
{
    receiving_end: ReceivingEnd<'p, 'c, 'b, FarmParameters, Security, Length>,
    lower: Lower,
    user: User,
}

impl<'p, 'c, 'b, FarmParameters, Security, Length, Lower, User> AsyncReceivingEnd<'p, 'c, 'b, FarmParameters, Security, Length, Lower, User>
where
    FarmParameters: CommunicationsOperationProcedureParameters<GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier>,
    Security: ProcessSecurity,
    Length: PacketLengthField,
    Lower: for<'r> Receive<Item<'r> = &'r mut [u8]>,
    User: for<'a> Deliver<Indication<'a>>,
{
    /// CCSDS 232.0-B-4 - 4.4 Protocol Procedures at the Receiving End
    pub fn new(receiving_end: ReceivingEnd<'p, 'c, 'b, FarmParameters, Security, Length>, lower: Lower, user: User) -> Self {
        Self { receiving_end, lower, user }
    }

    pub fn receiving_end(&self) -> &ReceivingEnd<'p, 'c, 'b, FarmParameters, Security, Length> {
        &self.receiving_end
    }

    pub fn receiving_end_mut(&mut self) -> &mut ReceivingEnd<'p, 'c, 'b, FarmParameters, Security, Length> {
        &mut self.receiving_end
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

    /// CCSDS 232.0-B-4 - 4.4 Protocol Procedures at the Receiving End
    pub async fn receive(&mut self, buffer: &mut [u8]) -> Result<(), WrapperError<Security, Lower, User>> {
        let data = match self.lower.receive(buffer).await {
            Ok(data) => data,
            Err(lower_error) => return Err(AsyncReceivingEndError::LowerError(lower_error)),
        };

        let mut receiving_end_indications = self.receiving_end.receive(data);

        loop {
            match receiving_end_indications.poll() {
                Ok(Some(indication)) => {
                    if let Err(user_error) = self.user.deliver(indication).await {
                        return Err(AsyncReceivingEndError::UserError(user_error));
                    }
                },
                Ok(None) => return Ok(()),
                Err(receiving_end_error) => return Err(AsyncReceivingEndError::ReceivingEndError(receiving_end_error)),
            }
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::test_support::block_on;

    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::test::transfer_frame;
    use crate::function::virtual_channel_reception_function::VirtualChannelReceptionFunctionError;
    use crate::service::MasterChannelIdentifier;
    use crate::service::ServiceType;
    use crate::service::async_test::TestChannelDecoding;
    use crate::service::async_test::TestIoError;
    use crate::service::async_test::TestUser;
    use crate::service::receiving_end::AsyncReceivingEndError;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
    use crate::service::test::Loopback;
    use crate::service::test::NotificationRecorder;
    use crate::service::test::RecordedIndication;
    use crate::service::test::SERVICE_DATA_UNIT_IDENTIFIER;
    use crate::service::test::TestParameters;
    use crate::service::test::expect;
    use crate::service::test::fixture;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::transfer;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;

    #[test]
    fn receive_delivers_each_indication() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        fixture!(sending_end, receiving_end, &master_channel_frame_service_access_points);

        let data = [1u8, 2, 3];
        let virtual_channel_access_request: VirtualChannelAccessRequest<_, TestParameters> = VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &data, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3), service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };
        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();

        assert_eq!(transfer(&mut expect(sending_end.virtual_channel_access_request(&virtual_channel_access_request).map_err(|_| ())), &mut channel_coding, &mut notification_recorder), Ok(()));

        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());
        let mut buffer = [0u8; 1024];

        async_receiving_end.lower_mut().store(channel_coding.received());

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Ok(()));
        assert_eq!(async_receiving_end.user().indications.count, 1);
        assert!(async_receiving_end.user().indications.find(RecordedIndication::VirtualChannelAccess).next().is_some_and(|record| record.data() == data));
    }

    #[test]
    fn returns_receiving_end_lower_and_user_errors() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        fixture!(_sending_end, receiving_end, &master_channel_frame_service_access_points);

        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());
        let mut buffer = [0u8; 1024];
        let virtual_channel_frame = transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 4, true);

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::LowerError(TestIoError::Exhausted)));

        async_receiving_end.lower_mut().failing = true;

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::LowerError(TestIoError::Rejected)));

        async_receiving_end.lower_mut().failing = false;
        async_receiving_end.lower_mut().store(&transfer_frame::<12>(SPACECRAFT_IDENTIFIER, 3, true));

        assert!(matches!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::ReceivingEndError(ReceivingEndError::VirtualChannelReceptionFunctionError(VirtualChannelReceptionFunctionError::ProcessSecurityError(_))))));

        async_receiving_end.lower_mut().store(&virtual_channel_frame);
        async_receiving_end.user_mut().failing = true;

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::UserError(TestIoError::Rejected)));
    }

    #[test]
    fn exposes_the_receiving_end_lower_and_user() {
        let master_channel_frame_service_access_points: [MasterChannelIdentifier; 0] = [];

        fixture!(_sending_end, receiving_end, &master_channel_frame_service_access_points);

        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());
        let mut buffer = [0u8; 4];

        assert_eq!(async_receiving_end.receiving_end_mut().buffer_release_signal(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3)), Ok(()));
        assert_eq!(async_receiving_end.receiving_end().communications_link_control_word(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3), 0, false, false, &mut buffer), Ok(()));

        async_receiving_end.lower_mut().failing = true;
        async_receiving_end.user_mut().failing = true;

        assert!(async_receiving_end.lower().failing);
        assert!(async_receiving_end.user().failing);
    }
}
