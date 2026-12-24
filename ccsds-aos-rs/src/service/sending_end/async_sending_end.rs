use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;

pub use crate::service::sending_end::AsyncSendingEndError;
pub use crate::service::sending_end::sending_end::SendingEnd;

use crate::function::ApplySecurity;
use crate::service::sending_end::ChannelCodingRequest;
use crate::service::sending_end::sending_end::ChannelCodingRequests;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::bitstream_service::bitstream_request::BitstreamRequest;
use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

type WrapperError<Security, Lower> = AsyncSendingEndError<<Security as ApplySecurity>::Error, <Lower as ErrorType>::Error>;

/// CCSDS 732.0-B-5 - 4.2 Protocol Procedures at the Sending End
pub struct AsyncSendingEnd<'p, 'c, 'b, Security, Lower> {
    sending_end: SendingEnd<'p, 'c, 'b, Security>,
    lower: Lower,
}

impl<'p, 'c, 'b, Security, Lower> AsyncSendingEnd<'p, 'c, 'b, Security, Lower>
where
    Security: ApplySecurity,
    Lower: for<'a> Deliver<&'a ChannelCodingRequest<'a>>,
{
    /// CCSDS 732.0-B-5 - 4.2 Protocol Procedures at the Sending End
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

    /// CCSDS 732.0-B-5 - 4.2.2.5 Packet Processing Function
    pub async fn release(&mut self) -> Result<(), WrapperError<Security, Lower>> {
        let channel_coding_requests = self.sending_end.release();

        Self::deliver(channel_coding_requests, &mut self.lower).await
    }

    /// CCSDS 732.0-B-5 - 4.1.4.3.4 B_PDU Bitstream Data Zone
    pub async fn release_virtual_channel(&mut self, global_virtual_channel_identifier: &GlobalVirtualChannelIdentifier) -> Result<(), WrapperError<Security, Lower>> {
        let channel_coding_request = match self.sending_end.release_virtual_channel(global_virtual_channel_identifier) {
            Ok(Some(channel_coding_request)) => channel_coding_request,
            Ok(None) => return Ok(()),
            Err(sending_end_error) => return Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        };

        match self.lower.deliver(&channel_coding_request).await {
            Ok(()) => Ok(()),
            Err(lower_error) => Err(AsyncSendingEndError::LowerError(lower_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 3.3.3.2.4 Effect On Receipt
    pub async fn virtual_channel_packet_request<PacketBuffer: AsRef<[u8]>>(&mut self, virtual_channel_packet_request: &VirtualChannelPacketRequest<PacketBuffer>) -> Result<(), WrapperError<Security, Lower>> {
        match self.sending_end.virtual_channel_packet_request(virtual_channel_packet_request) {
            Ok(channel_coding_requests) => Self::deliver(channel_coding_requests, &mut self.lower).await,
            Err(sending_end_error) => Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 3.4.3.2.4 Effect On Receipt
    pub async fn bitstream_request<BitstreamDataBuffer: AsRef<[u8]>>(&mut self, bitstream_request: &BitstreamRequest<BitstreamDataBuffer>) -> Result<(), WrapperError<Security, Lower>> {
        match self.sending_end.bitstream_request(bitstream_request) {
            Ok(channel_coding_requests) => Self::deliver(channel_coding_requests, &mut self.lower).await,
            Err(sending_end_error) => Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 3.5.3.2.4 Effect On Receipt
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

    /// CCSDS 732.0-B-5 - 3.7.3.2.4 Effect On Receipt
    pub async fn virtual_channel_frame_request<AosTransferFrameBuffer: AsRef<[u8]>>(&mut self, virtual_channel_frame_request: &VirtualChannelFrameRequest<AosTransferFrameBuffer>) -> Result<(), WrapperError<Security, Lower>> {
        let channel_coding_request = match self.sending_end.virtual_channel_frame_request(virtual_channel_frame_request) {
            Ok(Some(channel_coding_request)) => channel_coding_request,
            Ok(None) => return Ok(()),
            Err(sending_end_error) => return Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        };

        match self.lower.deliver(&channel_coding_request).await {
            Ok(()) => Ok(()),
            Err(lower_error) => Err(AsyncSendingEndError::LowerError(lower_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 3.8.3.2.4 Effect On Receipt
    pub async fn master_channel_frame_request<AosTransferFrameBuffer: AsRef<[u8]>>(&mut self, master_channel_frame_request: &MasterChannelFrameRequest<AosTransferFrameBuffer>) -> Result<(), WrapperError<Security, Lower>> {
        let channel_coding_request = match self.sending_end.master_channel_frame_request(master_channel_frame_request) {
            Ok(Some(channel_coding_request)) => channel_coding_request,
            Ok(None) => return Ok(()),
            Err(sending_end_error) => return Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        };

        match self.lower.deliver(&channel_coding_request).await {
            Ok(()) => Ok(()),
            Err(lower_error) => Err(AsyncSendingEndError::LowerError(lower_error)),
        }
    }

    /// CCSDS 732.0-B-5 - 4.2 Protocol Procedures at the Sending End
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
    use ccsds_io_rs::deliver::Deliver;
    use ccsds_io_rs::test_support::block_on;

    use crate::function::NoSpaceDataLinkSecurity;
    use crate::service::async_test::TestChannelCoding;
    use crate::service::async_test::TestIoError;
    use crate::service::bitstream_service::bitstream_request::BitstreamRequest;
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service::master_channel_frame_service::master_channel_frame_request::MasterChannelFrameRequest;
    use crate::service::sending_end::AsyncSendingEndError;
    use crate::service::sending_end::ChannelCodingRequest;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::async_sending_end::AsyncSendingEnd;
    use crate::service::test::LONG_SPACE_PACKET;
    use crate::service::test::TRANSFER_FRAME_LENGTH;
    use crate::service::test::expect;
    use crate::service::test::frame_service_fixture;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::insert_fixture;
    use crate::service::test::master_channel_identifier;
    use crate::service::test::transfer_frame;
    use crate::service::virtual_channel_access_service::virtual_channel_access_request::VirtualChannelAccessRequest;
    use crate::service::virtual_channel_frame_service::virtual_channel_frame_request::VirtualChannelFrameRequest;
    use crate::service::virtual_channel_operational_control_field_service::virtual_channel_operational_control_field_request::VirtualChannelOperationalControlFieldRequest;
    use crate::service::virtual_channel_packet_service::virtual_channel_packet_request::VirtualChannelPacketRequest;

    fn virtual_channel_packet_request() -> VirtualChannelPacketRequest<&'static [u8]> {
        VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0), packet_version_number: 0 }
    }

    fn insert_and_operational_control_field_requests<Lower: for<'a> Deliver<&'a ChannelCodingRequest<'a>>>(async_sending_end: &mut AsyncSendingEnd<'_, '_, '_, NoSpaceDataLinkSecurity, Lower>) {
        expect(async_sending_end.sending_end_mut().insert_request(&InsertRequest { insert_service_data_unit: &[0x11, 0x22], physical_channel_name: "test" }));
        expect(async_sending_end.sending_end_mut().virtual_channel_operational_control_field_request(&VirtualChannelOperationalControlFieldRequest { operational_control_field_service_data_unit: &[0x01, 0x02, 0x03, 0x04], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 0) }));
    }

    #[test]
    fn delivers_the_transfer_frames_of_each_service_data_unit_request() {
        insert_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new());

        insert_and_operational_control_field_requests(&mut async_sending_end);

        assert_eq!(block_on(async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request())), Ok(()));
        assert_eq!(block_on(async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request())), Ok(()));
        assert_eq!(block_on(async_sending_end.release()), Ok(()));
        assert_eq!(async_sending_end.lower().count, 2);
        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 20], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })), Ok(()));
        assert_eq!(async_sending_end.lower().count, 3);
        assert_eq!(block_on(async_sending_end.bitstream_request(&BitstreamRequest { bitstream_data: &[0xAB, 0xC0], number_of_bits: 12, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2) })), Ok(()));
        assert_eq!(block_on(async_sending_end.release()), Ok(()));
        assert_eq!(async_sending_end.lower().count, 5);
        assert_eq!(block_on(async_sending_end.release_virtual_channel(&global_virtual_channel_identifier(1, 3))), Ok(()));
        assert_eq!(async_sending_end.lower().count, 6);
        assert_eq!(async_sending_end.lower().sent.length, 6 * TRANSFER_FRAME_LENGTH);
    }

    #[test]
    fn delivers_the_transfer_frames_of_each_frame_request() {
        frame_service_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new());
        let virtual_channel_frame = transfer_frame(1, 1, 0);
        let master_channel_frame = transfer_frame(2, 0, 0);

        assert_eq!(block_on(async_sending_end.virtual_channel_frame_request(&VirtualChannelFrameRequest { frame: &virtual_channel_frame, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })), Ok(()));
        assert_eq!(block_on(async_sending_end.master_channel_frame_request(&MasterChannelFrameRequest { frame: &master_channel_frame, master_channel_identifier: master_channel_identifier(2) })), Ok(()));
        assert_eq!(async_sending_end.lower().count, 2);
        assert_eq!(&async_sending_end.lower().sent.buffer[..TRANSFER_FRAME_LENGTH], &virtual_channel_frame);
    }

    #[test]
    fn returns_sending_end_and_lower_errors() {
        insert_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new());

        assert!(matches!(block_on(async_sending_end.virtual_channel_packet_request(&VirtualChannelPacketRequest { packet: &LONG_SPACE_PACKET, global_virtual_channel_identifier: global_virtual_channel_identifier(1, 5), packet_version_number: 0 })), Err(AsyncSendingEndError::SendingEndError(_))));
        assert_eq!(block_on(async_sending_end.release_virtual_channel(&global_virtual_channel_identifier(1, 5))), Err(AsyncSendingEndError::SendingEndError(SendingEndError::UnmanagedServiceAccessPoint)));
        assert!(matches!(block_on(async_sending_end.virtual_channel_frame_request(&VirtualChannelFrameRequest { frame: &transfer_frame(1, 1, 0), global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })), Err(AsyncSendingEndError::SendingEndError(_))));
        assert!(matches!(block_on(async_sending_end.master_channel_frame_request(&MasterChannelFrameRequest { frame: &transfer_frame(2, 0, 0), master_channel_identifier: master_channel_identifier(2) })), Err(AsyncSendingEndError::SendingEndError(_))));

        insert_and_operational_control_field_requests(&mut async_sending_end);
        async_sending_end.lower_mut().capacity = 0;

        assert_eq!(block_on(async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request())), Ok(()));
        assert_eq!(block_on(async_sending_end.virtual_channel_packet_request(&virtual_channel_packet_request())), Err(AsyncSendingEndError::LowerError(TestIoError::Rejected)));
        assert_eq!(block_on(async_sending_end.virtual_channel_access_request(&VirtualChannelAccessRequest { virtual_channel_access_service_data_unit: &[0xC0; 20], global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1) })), Err(AsyncSendingEndError::LowerError(TestIoError::Rejected)));
        assert_eq!(block_on(async_sending_end.release_virtual_channel(&global_virtual_channel_identifier(1, 3))), Err(AsyncSendingEndError::LowerError(TestIoError::Rejected)));
        assert_eq!(async_sending_end.lower().count, 0);
    }

    #[test]
    fn exposes_the_sending_end_and_lower() {
        insert_fixture!(sending_end, _receiving_end);

        let mut async_sending_end = AsyncSendingEnd::new(sending_end, TestChannelCoding::new());

        async_sending_end.lower_mut().capacity = 4;

        assert_eq!(async_sending_end.sending_end_mut().virtual_channel_generation_functions.len(), 4);
        assert_eq!(async_sending_end.sending_end().bitstream_processing_functions.len(), 1);
        assert_eq!(async_sending_end.lower().capacity, 4);
    }
}
