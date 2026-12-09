pub use crate::function::packet_transfer::PacketTransferError;
pub use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;
pub use crate::service::packet_service::packet_request::PacketRequest;

use core::future::Future;

use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::protocol_data_unit::space_packet::SPACE_PACKET_MAXIMUM_LENGTH;
use crate::protocol_data_unit::space_packet::SPACE_PACKET_MINIMUM_LENGTH;

/// CCSDS 133.0-B-2 - 4.2.3 Packet Transfer Function
pub struct PacketTransfer<Sender> {
    pub sender: Sender,
    pub maximum_packet_length: usize,
}

impl<Sender> PacketTransfer<Sender> {
    /// CCSDS 133.0-B-2 - 4.2.3 Packet Transfer Function
    pub fn new(sender: Sender, maximum_packet_length: usize) -> Result<Self, PacketTransferError> {
        if !(SPACE_PACKET_MINIMUM_LENGTH..=SPACE_PACKET_MAXIMUM_LENGTH).contains(&maximum_packet_length) {
            return Err(PacketTransferError::InvalidMaximumPacketLength);
        }

        Ok(Self {
            sender,
            maximum_packet_length,
        })
    }

    /// CCSDS 133.0-B-2 - 4.2.3 Packet Transfer Function
    pub fn transfer_sync<'p>(&mut self, space_packet: &SpacePacket<'p>) -> Result<(), PacketTransferError<<Sender as SyncSender<SpacePacket<'p>>>::Error>>
    where
        Sender: SyncSender<SpacePacket<'p>>,
    {
        if space_packet.buffer.len() > self.maximum_packet_length {
            return Err(PacketTransferError::PacketLengthExceedsMaximum);
        }

        match self.sender.send(space_packet) {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(PacketTransferError::SenderError(sender_error)),
        }
    }

    /// CCSDS 133.0-B-2 - 4.2.3 Packet Transfer Function
    pub async fn transfer_async<'p>(&mut self, space_packet: &SpacePacket<'p>) -> Result<(), PacketTransferError<<Sender as AsyncSender<SpacePacket<'p>>>::Error>>
    where
        Sender: AsyncSender<SpacePacket<'p>>,
    {
        if space_packet.buffer.len() > self.maximum_packet_length {
            return Err(PacketTransferError::PacketLengthExceedsMaximum);
        }

        match self.sender.send(space_packet).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(PacketTransferError::SenderError(sender_error)),
        }
    }

    /// CCSDS 133.0-B-2 - 3.3.3.2.4 Effect on Receipt
    pub fn transfer_packet_request_sync<'p, QualityOfServiceRequirement>(&mut self, packet_request: &PacketRequest<'p, QualityOfServiceRequirement>) -> Result<(), PacketTransferError<<Sender as SyncSender<PacketRequest<'p, QualityOfServiceRequirement>>>::Error>>
    where
        Sender: SyncSender<PacketRequest<'p, QualityOfServiceRequirement>>,
    {
        if packet_request.space_packet.buffer.len() > self.maximum_packet_length {
            return Err(PacketTransferError::PacketLengthExceedsMaximum);
        }

        match self.sender.send(packet_request) {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(PacketTransferError::SenderError(sender_error)),
        }
    }

    /// CCSDS 133.0-B-2 - 3.3.3.2.4 Effect on Receipt
    pub async fn transfer_packet_request_async<'p, QualityOfServiceRequirement>(&mut self, packet_request: &PacketRequest<'p, QualityOfServiceRequirement>) -> Result<(), PacketTransferError<<Sender as AsyncSender<PacketRequest<'p, QualityOfServiceRequirement>>>::Error>>
    where
        Sender: AsyncSender<PacketRequest<'p, QualityOfServiceRequirement>>,
    {
        if packet_request.space_packet.buffer.len() > self.maximum_packet_length {
            return Err(PacketTransferError::PacketLengthExceedsMaximum);
        }

        match self.sender.send(packet_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(PacketTransferError::SenderError(sender_error)),
        }
    }
}

impl<'p, Sender, QualityOfServiceRequirement> SyncSender<PacketRequest<'p, QualityOfServiceRequirement>> for PacketTransfer<Sender>
where
    Sender: SyncSender<PacketRequest<'p, QualityOfServiceRequirement>>,
{
    type Error = PacketTransferError<<Sender as SyncSender<PacketRequest<'p, QualityOfServiceRequirement>>>::Error>;

    /// CCSDS 133.0-B-2 - 3.3.3.2.4 Effect on Receipt
    fn send(&mut self, packet_request: &PacketRequest<'p, QualityOfServiceRequirement>) -> Result<(), Self::Error> {
        self.transfer_packet_request_sync(packet_request)
    }
}

impl<'p, Sender, QualityOfServiceRequirement> AsyncSender<PacketRequest<'p, QualityOfServiceRequirement>> for PacketTransfer<Sender>
where
    Sender: AsyncSender<PacketRequest<'p, QualityOfServiceRequirement>>,
{
    type Error = PacketTransferError<<Sender as AsyncSender<PacketRequest<'p, QualityOfServiceRequirement>>>::Error>;

    /// CCSDS 133.0-B-2 - 3.3.3.2.4 Effect on Receipt
    fn send(&mut self, packet_request: &PacketRequest<'p, QualityOfServiceRequirement>) -> impl Future<Output = Result<(), Self::Error>> {
        self.transfer_packet_request_async(packet_request)
    }
}

#[cfg(test)]
mod test {
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::packet_transfer::PacketTransferError;
    use crate::function::packet_transfer::packet_transfer::PacketTransfer;
    use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;
    use crate::service::packet_service::packet_request::PacketRequest;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum TransferService {
        TypeA,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct SenderUnavailable;

    struct RecordingSender {
        available: bool,
        application_process_identifier: Option<u16>,
        length: usize,
        quality_of_service_requirement: Option<TransferService>,
    }

    impl<'p> SyncSender<SpacePacket<'p>> for RecordingSender {
        type Error = SenderUnavailable;

        fn send(&mut self, space_packet: &SpacePacket<'p>) -> Result<(), Self::Error> {
            if !self.available {
                return Err(SenderUnavailable);
            }

            self.application_process_identifier = Some(space_packet.packet_primary_header.packet_identification().application_process_identifier());
            self.length = space_packet.buffer.len();

            Ok(())
        }
    }

    impl<'p> SyncSender<PacketRequest<'p, TransferService>> for RecordingSender {
        type Error = SenderUnavailable;

        fn send(&mut self, packet_request: &PacketRequest<'p, TransferService>) -> Result<(), Self::Error> {
            self.quality_of_service_requirement = packet_request.quality_of_service_requirement;

            SyncSender::<SpacePacket<'p>>::send(self, &packet_request.space_packet)
        }
    }

    impl<'p> AsyncSender<SpacePacket<'p>> for RecordingSender {
        type Error = SenderUnavailable;

        fn send(&mut self, space_packet: &SpacePacket<'p>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::<SpacePacket<'p>>::send(self, space_packet);

            async move { result }
        }
    }

    impl<'p> AsyncSender<PacketRequest<'p, TransferService>> for RecordingSender {
        type Error = SenderUnavailable;

        fn send(&mut self, packet_request: &PacketRequest<'p, TransferService>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::<PacketRequest<'p, TransferService>>::send(self, packet_request);

            async move { result }
        }
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    fn packet_transfer(available: bool, maximum_packet_length: usize) -> PacketTransfer<RecordingSender> {
        let sender = RecordingSender {
            available,
            application_process_identifier: None,
            length: 0,
            quality_of_service_requirement: None,
        };

        match PacketTransfer::new(sender, maximum_packet_length) {
            Ok(packet_transfer) => packet_transfer,
            Err(packet_transfer_error) => panic!("invalid packet transfer: {:?}", packet_transfer_error),
        }
    }

    fn space_packet(buffer: &[u8]) -> SpacePacket<'_> {
        match SpacePacket::new(buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        }
    }

    #[test]
    fn transfers_space_packet() {
        let mut packet_transfer = packet_transfer(true, 64);
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        if let Err(packet_transfer_error) = packet_transfer.transfer_sync(&space_packet(&buffer)) {
            panic!("packet transfer failed: {:?}", packet_transfer_error);
        }

        assert_eq!(packet_transfer.sender.application_process_identifier, Some(0x123));
        assert_eq!(packet_transfer.sender.length, 8);
    }

    #[test]
    fn transfers_space_packet_asynchronously() {
        let mut packet_transfer = packet_transfer(true, 64);
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        if let Err(packet_transfer_error) = block_on(packet_transfer.transfer_async(&space_packet(&buffer))) {
            panic!("packet transfer failed: {:?}", packet_transfer_error);
        }

        assert_eq!(packet_transfer.sender.length, 8);
    }

    #[test]
    fn transfers_packet_request_with_quality_of_service_requirement() {
        let mut packet_transfer = packet_transfer(true, 64);
        let buffer = [0x11, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        let packet_request = match PacketRequest::new(space_packet(&buffer), 0x123, Some(TransferService::TypeA)) {
            Ok(packet_request) => packet_request,
            Err(packet_service_error) => panic!("invalid packet request: {:?}", packet_service_error),
        };

        if let Err(packet_transfer_error) = packet_transfer.transfer_packet_request_sync(&packet_request) {
            panic!("packet transfer failed: {:?}", packet_transfer_error);
        }

        assert_eq!(packet_transfer.sender.length, 7);
        assert_eq!(packet_transfer.sender.quality_of_service_requirement, Some(TransferService::TypeA));
    }

    #[test]
    fn rejects_packet_length_exceeding_maximum() {
        let mut packet_transfer = packet_transfer(true, 7);
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        assert_eq!(packet_transfer.transfer_sync(&space_packet(&buffer)).err(), Some(PacketTransferError::PacketLengthExceedsMaximum));
        assert_eq!(packet_transfer.sender.application_process_identifier, None);
    }

    #[test]
    fn propagates_sender_error() {
        let mut packet_transfer = packet_transfer(false, 64);
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        assert_eq!(packet_transfer.transfer_sync(&space_packet(&buffer)).err(), Some(PacketTransferError::SenderError(SenderUnavailable)));
    }

    #[test]
    fn rejects_invalid_maximum_packet_length() {
        let sender = RecordingSender {
            available: true,
            application_process_identifier: None,
            length: 0,
            quality_of_service_requirement: None,
        };

        assert!(matches!(PacketTransfer::new(sender, 6), Err(PacketTransferError::InvalidMaximumPacketLength)));
    }

    #[test]
    fn accepts_packet_request_passed_to_service_provider() {
        let mut packet_transfer = packet_transfer(true, 64);
        let buffer = [0x11, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        let packet_request = match PacketRequest::new(space_packet(&buffer), 0x123, Some(TransferService::TypeA)) {
            Ok(packet_request) => packet_request,
            Err(packet_service_error) => panic!("invalid packet request: {:?}", packet_service_error),
        };

        if let Err(packet_transfer_error) = SyncSender::send(&mut packet_transfer, &packet_request) {
            panic!("packet transfer failed: {:?}", packet_transfer_error);
        }

        assert_eq!(packet_transfer.sender.length, 7);
        assert_eq!(packet_transfer.sender.quality_of_service_requirement, Some(TransferService::TypeA));
    }

    #[test]
    fn accepts_packet_request_passed_to_service_provider_asynchronously() {
        let mut packet_transfer = packet_transfer(true, 64);
        let buffer = [0x11, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        let packet_request = match PacketRequest::new(space_packet(&buffer), 0x123, Some(TransferService::TypeA)) {
            Ok(packet_request) => packet_request,
            Err(packet_service_error) => panic!("invalid packet request: {:?}", packet_service_error),
        };

        if let Err(packet_transfer_error) = block_on(AsyncSender::send(&mut packet_transfer, &packet_request)) {
            panic!("packet transfer failed: {:?}", packet_transfer_error);
        }

        assert_eq!(packet_transfer.sender.length, 7);
        assert_eq!(packet_transfer.sender.quality_of_service_requirement, Some(TransferService::TypeA));
    }
}
