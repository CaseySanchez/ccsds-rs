use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::receive::Receive;

pub use crate::service::receiving_end::AsyncReceivingEndError;
pub use crate::service::receiving_end::receiving_end::ReceivingEnd;

use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::service::UslpSpaceDataLinkProtocolParameters;
use crate::service::receiving_end::Indication;

type WrapperError<Security, Lower, User> = AsyncReceivingEndError<<Security as ProcessSecurity>::Error, <Lower as ErrorType>::Error, <User as ErrorType>::Error>;

/// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct AsyncReceivingEnd<'p, 'c, 'b, Parameters, Security, Length, Lower, User>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
{
    receiving_end: ReceivingEnd<'p, 'c, 'b, Parameters, Security, Length>,
    lower: Lower,
    user: User,
}

impl<'p, 'c, 'b, Parameters, Security, Length, Lower, User> AsyncReceivingEnd<'p, 'c, 'b, Parameters, Security, Length, Lower, User>
where
    Parameters: UslpSpaceDataLinkProtocolParameters,
    Security: ProcessSecurity,
    Length: PacketLengthField,
    Lower: for<'r> Receive<Item<'r> = &'r mut [u8]>,
    User: for<'a> Deliver<Indication<'a>>,
{
    /// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(receiving_end: ReceivingEnd<'p, 'c, 'b, Parameters, Security, Length>, lower: Lower, user: User) -> Self {
        Self { receiving_end, lower, user }
    }

    pub fn receiving_end(&self) -> &ReceivingEnd<'p, 'c, 'b, Parameters, Security, Length> {
        &self.receiving_end
    }

    pub fn receiving_end_mut(&mut self) -> &mut ReceivingEnd<'p, 'c, 'b, Parameters, Security, Length> {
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

    /// CCSDS 732.1-B-3 - 4.3 Protocol Procedures at the Receiving End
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
    use crate::function::test::space_packet;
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
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::test::transfer;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    #[test]
    fn receive_delivers_each_indication() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();
        let packet = space_packet::<10>(0x22);
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: &packet, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };

        for _ in 0..2 {
            assert_eq!(sending_end.virtual_channel_packet_request(&virtual_channel_packet_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Ok(()));
        }

        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());
        let mut buffer = [0u8; 1024];

        async_receiving_end.lower_mut().store(channel_coding.received());

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Ok(()));
        assert_eq!(async_receiving_end.user().indications.find(RecordedIndication::VirtualChannelPacket).filter(|record| record.data() == packet).count(), 2);
    }

    #[test]
    fn returns_receiving_end_lower_and_user_errors() {
        loopback_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();
        let mut notification_recorder = NotificationRecorder::new();
        let packet = space_packet::<10>(0x22);
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: &packet, global_virtual_channel_identifier: global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 2), packet_version_number: 0, service_data_unit_identifier: SERVICE_DATA_UNIT_IDENTIFIER, service_type: ServiceType::Expedited };

        assert_eq!(sending_end.virtual_channel_packet_request(&virtual_channel_packet_request).and_then(|mut sending_end_outputs| transfer(&mut sending_end_outputs, &mut channel_coding, &mut notification_recorder)), Ok(()));

        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());
        let mut buffer = [0u8; 1024];

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::LowerError(TestIoError::Exhausted)));

        async_receiving_end.lower_mut().failing = true;

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::LowerError(TestIoError::Rejected)));

        async_receiving_end.lower_mut().failing = false;
        async_receiving_end.lower_mut().store(channel_coding.received());
        async_receiving_end.user_mut().failing = true;

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::UserError(TestIoError::Rejected)));

        async_receiving_end.lower_mut().store(channel_coding.received());
        async_receiving_end.receiving_end_mut().virtual_channel_packet_extraction_functions = &mut [];

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::ReceivingEndError(ReceivingEndError::UnmanagedServiceAccessPoint)));
    }

    #[test]
    fn exposes_the_receiving_end_lower_and_user() {
        loopback_fixture!(_sending_end, receiving_end);

        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());

        async_receiving_end.receiving_end_mut().frame_loss_signal();
        async_receiving_end.lower_mut().failing = true;
        async_receiving_end.user_mut().failing = true;

        assert!(async_receiving_end.receiving_end().report(&global_virtual_channel_identifier(SPACECRAFT_IDENTIFIER, 3)).is_some());
        assert!(async_receiving_end.lower().failing);
        assert!(async_receiving_end.user().failing);
    }
}
