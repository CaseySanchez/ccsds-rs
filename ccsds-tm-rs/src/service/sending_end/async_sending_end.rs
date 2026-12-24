use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;

pub use crate::service::sending_end::AsyncSendingEndError;
pub use crate::service::sending_end::sending_end::SendingEnd;

use crate::function::ApplySecurity;
use crate::service::sending_end::ChannelCodingRequest;
use crate::service::sending_end::sending_end::ChannelCodingRequests;
use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

type WrapperError<Security, Lower> = AsyncSendingEndError<<Security as ApplySecurity>::Error, <Lower as ErrorType>::Error>;

/// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
pub struct AsyncSendingEnd<'p, 'c, 'b, Security, Lower> {
    sending_end: SendingEnd<'p, 'c, 'b, Security>,
    lower: Lower,
}

impl<'p, 'c, 'b, Security, Lower> AsyncSendingEnd<'p, 'c, 'b, Security, Lower>
where
    Security: ApplySecurity,
    Lower: for<'a> Deliver<&'a ChannelCodingRequest<'a>>,
{
    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    pub fn new(sending_end: SendingEnd<'p, 'c, 'b, Security>, lower: Lower) -> Self {
        Self { sending_end, lower }
    }

    pub fn sending_end(&self) -> &SendingEnd<'p, 'c, 'b, Security> {
        &self.sending_end
    }

    pub fn sending_end_mut(&mut self) -> &mut SendingEnd<'p, 'c, 'b, Security> {
        &mut self.sending_end
    }

    pub fn lower(&self) -> &Lower {
        &self.lower
    }

    pub fn lower_mut(&mut self) -> &mut Lower {
        &mut self.lower
    }

    /// CCSDS 132.0-B-3 - 4.2.2.5 Packet Processing Function
    pub async fn release(&mut self) -> Result<(), WrapperError<Security, Lower>> {
        let channel_coding_requests = self.sending_end.release();

        Self::deliver(channel_coding_requests, &mut self.lower).await
    }

    /// CCSDS 132.0-B-3 - 3.3.3.2.4 Effect On Receipt
    pub async fn virtual_channel_packet_request<PacketBuffer: AsRef<[u8]>>(&mut self, virtual_channel_packet_request: &VirtualChannelPacketRequest<PacketBuffer>) -> Result<(), WrapperError<Security, Lower>> {
        match self.sending_end.virtual_channel_packet_request(virtual_channel_packet_request) {
            Ok(channel_coding_requests) => Self::deliver(channel_coding_requests, &mut self.lower).await,
            Err(sending_end_error) => Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.4.3.2.4 Effect On Receipt
    pub async fn virtual_channel_access_request<VirtualChannelAccessServiceDataUnitBuffer: AsRef<[u8]>>(&mut self, virtual_channel_access_request: &VirtualChannelAccessRequest<VirtualChannelAccessServiceDataUnitBuffer>) -> Result<(), WrapperError<Security, Lower>> {
        let channel_coding_request = match self.sending_end.virtual_channel_access_request(virtual_channel_access_request) {
            Ok(Some(channel_coding_request)) => channel_coding_request,
            Ok(None) => return Ok(()),
            Err(sending_end_error) => return Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        };

        match self.lower.deliver(&channel_coding_request).await {
            Ok(()) => Ok(()),
            Err(lower_error) => Err(AsyncSendingEndError::LowerError(lower_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.7.3.2.4 Effect On Receipt
    pub async fn virtual_channel_frame_request<TmTransferFrameBuffer: AsRef<[u8]>>(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<TmTransferFrameBuffer>) -> Result<(), WrapperError<Security, Lower>> {
        let channel_coding_request = match self.sending_end.virtual_channel_frame_request(virtual_channel_frame_request) {
            Ok(channel_coding_request) => channel_coding_request,
            Err(sending_end_error) => return Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        };

        match self.lower.deliver(&channel_coding_request).await {
            Ok(()) => Ok(()),
            Err(lower_error) => Err(AsyncSendingEndError::LowerError(lower_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 3.10.3.2.4 Effect On Receipt
    pub async fn master_channel_frame_request<TmTransferFrameBuffer: AsRef<[u8]>>(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<TmTransferFrameBuffer>) -> Result<(), WrapperError<Security, Lower>> {
        let channel_coding_request = match self.sending_end.master_channel_frame_request(master_channel_frame_request) {
            Ok(channel_coding_request) => channel_coding_request,
            Err(sending_end_error) => return Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        };

        match self.lower.deliver(&channel_coding_request).await {
            Ok(()) => Ok(()),
            Err(lower_error) => Err(AsyncSendingEndError::LowerError(lower_error)),
        }
    }

    /// CCSDS 132.0-B-3 - 4.2 Protocol Procedures at the Sending End
    async fn deliver(mut channel_coding_requests: ChannelCodingRequests<'_, 'c, 'b, Security>, lower: &mut Lower) -> Result<(), WrapperError<Security, Lower>> {
        loop {
            match channel_coding_requests.poll() {
                Ok(Some(channel_coding_request)) => {
                    if let Err(lower_error) = lower.deliver(&channel_coding_request).await {
                        return Err(AsyncSendingEndError::LowerError(lower_error));
                    }
                },
                Ok(None) => return Ok(()),
                Err(sending_end_error) => return Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
            }
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::test_support::block_on;

    use crate::service::VirtualChannelAccessStatusFields;
    use crate::service::async_test::TestChannelCoding;
    use crate::service::async_test::TestIoError;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::master_channel_operational_control_field_service::master_channel_operational_control_field_request::MasterChannelOperationalControlFieldRequest;
    use crate::service::sending_end::AsyncSendingEndError;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::async_sending_end::AsyncSendingEnd;
    use crate::service::sending_end::sending_end::test::transfer_frame;
    use crate::service::test::LONG_SPACE_PACKET;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::expect;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::loopback_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    fn master_channel_operational_control_field_request() -> MasterChannelOperationalControlFieldRequest<&'static [u8]> {
        MasterChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], master_channel_identifier: master_channel_identifier(1) }
    }

    fn virtual_channel_access_request(virtual_channel_identifier: u8) -> VirtualChannelAccessRequest<&'static [u8]> {
        VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 20], virtual_channel_access_status_fields: VirtualChannelAccessStatusFields { packet_order_flag: 0, segment_length_identifier: 3, first_header_pointer: 0 }, global_virtual_channel_identifier: global_virtual_channel_identifier(1, virtual_channel_identifier) }
    }

    #[test]
    fn delivers_the_transfer_frames_of_each_request() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new());
        let virtual_channel_frame = transfer_frame(1);
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 };

        expect(async_sending_end.sending_end_mut().master_channel_operational_control_field_request(&master_channel_operational_control_field_request()));

        assert_eq!(block_on(async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request)), Ok(()));
        assert_eq!(block_on(async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request)), Ok(()));
        assert_eq!(block_on(async_sending_end.release()), Ok(()));
        assert_eq!(async_sending_end.lower().count, 2);
        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(1))), Ok(()));
        assert_eq!(async_sending_end.lower().count, 3);
        assert_eq!(block_on(async_sending_end.virtual_channel_frame_request(&VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })), Ok(()));
        assert_eq!(block_on(async_sending_end.master_channel_frame_request(&MasterChannelFrameRequest { frame: &virtual_channel_frame, master_channel_identifier: master_channel_identifier(1) })), Ok(()));
        assert_eq!(async_sending_end.lower().count, 5);
        assert_eq!(async_sending_end.lower().sent.length, 5 * TRANSFER_FRAME_LENGTH);
    }

    #[test]
    fn returns_sending_end_and_lower_errors() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new());
        let virtual_channel_frame = transfer_frame(1);
        let virtual_channel_packet_request = VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 };

        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(3))), Err(AsyncSendingEndError::SendingEndError(SendingEndError::UnmanagedServiceAccessPoint)));
        assert!(matches!(block_on(async_sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), packet_version_number: 0 })), Err(AsyncSendingEndError::SendingEndError(_))));

        expect(async_sending_end.sending_end_mut().master_channel_operational_control_field_request(&master_channel_operational_control_field_request()));
        async_sending_end.lower_mut().capacity = 0;

        assert_eq!(block_on(async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request)), Ok(()));
        assert_eq!(block_on(async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request)), Err(AsyncSendingEndError::LowerError(TestIoError::Rejected)));
        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&virtual_channel_access_request(1))), Err(AsyncSendingEndError::LowerError(TestIoError::Rejected)));
        assert_eq!(block_on(async_sending_end.virtual_channel_frame_request(&VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })), Err(AsyncSendingEndError::LowerError(TestIoError::Rejected)));
        assert_eq!(block_on(async_sending_end.master_channel_frame_request(&MasterChannelFrameRequest { frame: &virtual_channel_frame, master_channel_identifier: master_channel_identifier(1) })), Err(AsyncSendingEndError::LowerError(TestIoError::Rejected)));
    }

    #[test]
    fn exposes_the_sending_end_and_lower() {
        loopback_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new());

        async_sending_end.lower_mut().capacity = 4;

        assert_eq!(async_sending_end.sending_end_mut().master_channel_operational_control_field_request(&master_channel_operational_control_field_request()), Ok(()));
        assert_eq!(async_sending_end.sending_end().virtual_channel_generation_functions.len(), 3);
        assert_eq!(async_sending_end.lower().capacity, 4);
    }
}
