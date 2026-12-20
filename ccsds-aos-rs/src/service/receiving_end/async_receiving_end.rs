use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::receive::Receive;

pub use crate::service::receiving_end::AsyncReceivingEndError;
pub use crate::service::receiving_end::receiving_end::ReceivingEnd;

use crate::function::PacketLengthField;
use crate::function::ProcessSecurity;
use crate::service::receiving_end::Indication;

type WrapperError<Security, Lower, User> = AsyncReceivingEndError<<Security as ProcessSecurity>::Error, <Lower as ErrorType>::Error, <User as ErrorType>::Error>;

/// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
pub struct AsyncReceivingEnd<'p, 'c, 'b, Security, Length, Lower, User> {
    receiving_end: ReceivingEnd<'p, 'c, 'b, Security, Length>,
    lower: Lower,
    user: User,
}

impl<'p, 'c, 'b, Security, Length, Lower, User> AsyncReceivingEnd<'p, 'c, 'b, Security, Length, Lower, User>
where
    Security: ProcessSecurity,
    Length: PacketLengthField,
    Lower: for<'r> Receive<Item<'r> = &'r mut [u8]>,
    User: for<'a> Deliver<Indication<'a>>,
{
    /// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(receiving_end: ReceivingEnd<'p, 'c, 'b, Security, Length>, lower: Lower, user: User) -> Self {
        Self { receiving_end, lower, user }
    }

    pub fn receiving_end(&self) -> &ReceivingEnd<'p, 'c, 'b, Security, Length> {
        &self.receiving_end
    }

    pub fn receiving_end_mut(&mut self) -> &mut ReceivingEnd<'p, 'c, 'b, Security, Length> {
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

    /// CCSDS 732.0-B-5 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive(&mut self, buffer: &mut [u8]) -> Result<(), WrapperError<Security, Lower, User>> {
        let data = match self.lower.receive(buffer).await {
            Ok(data) => data,
            Err(lower_error) => return Err(AsyncReceivingEndError::LowerError(lower_error)),
        };

        let mut receiving_end_indications = match self.receiving_end.receive(data) {
            Ok(receiving_end_indications) => receiving_end_indications,
            Err(receiving_end_error) => return Err(AsyncReceivingEndError::ReceivingEndError(receiving_end_error)),
        };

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

    use crate::service::async_test::TestChannelDecoding;
    use crate::service::async_test::TestIoError;
    use crate::service::async_test::TestUser;
    use crate::service::receiving_end::AsyncReceivingEndError;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
    use crate::service::test::LONG_SPACE_PACKET;
    use crate::service::test::Loopback;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::expect;
    use crate::service::test::frame_service_fixture;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    #[test]
    fn delivers_the_indications_of_each_received_transfer_frame() {
        frame_service_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();

        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        channel_coding.store_all(sending_end.release());

        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());
        let mut buffer = [0u8; 4 * TRANSFER_FRAME_LENGTH];

        async_receiving_end.lower_mut().store(&channel_coding.buffer[..channel_coding.length]);

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Ok(()));
        assert_eq!(async_receiving_end.user().indications.packet_count, 1);
        assert_eq!(async_receiving_end.user().indications.packet(0), &LONG_SPACE_PACKET);
    }

    #[test]
    fn returns_receiving_end_lower_and_user_errors() {
        frame_service_fixture!(sending_end, receiving_end);

        let mut channel_coding = Loopback::new();

        channel_coding.store_all(expect(sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 })));
        channel_coding.store_all(sending_end.release());

        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());
        let mut buffer = [0u8; 4 * TRANSFER_FRAME_LENGTH];

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::LowerError(TestIoError::Exhausted)));

        async_receiving_end.lower_mut().failing = true;

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::LowerError(TestIoError::Rejected)));

        async_receiving_end.lower_mut().failing = false;
        async_receiving_end.lower_mut().store(&channel_coding.buffer[..TRANSFER_FRAME_LENGTH + 1]);

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::ReceivingEndError(ReceivingEndError::InvalidReceivedLength)));

        async_receiving_end.user_mut().failing = true;
        async_receiving_end.lower_mut().store(&channel_coding.buffer[..channel_coding.length]);

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)), Err(AsyncReceivingEndError::UserError(TestIoError::Rejected)));
        assert_eq!(async_receiving_end.user().indications.packet_count, 0);
    }

    #[test]
    fn exposes_the_receiving_end_lower_and_user() {
        frame_service_fixture!(_sending_end, receiving_end);

        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, TestChannelDecoding::new(), TestUser::new());

        async_receiving_end.lower_mut().failing = true;
        async_receiving_end.user_mut().failing = true;
        async_receiving_end.receiving_end_mut().frame_loss_signal();

        assert_eq!(async_receiving_end.receiving_end().virtual_channel_reception_functions.len(), 1);
        assert!(async_receiving_end.lower().failing);
        assert!(async_receiving_end.user().failing);
    }
}
