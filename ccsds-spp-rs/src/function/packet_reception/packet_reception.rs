pub use crate::function::ServiceAccessPoint;
pub use crate::function::packet_reception::PacketReceptionError;
pub use crate::service::octet_string_service::octet_string_indication::OctetStringIndication;
pub use crate::service::packet_service::packet_indication::PacketIndication;

use ccsds_io_rs::async_receiver::AsyncReceiver;
use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_receiver::SyncReceiver;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::function::packet_reception::PacketReceptionDelivery;
use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;

/// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
pub struct PacketReception<'c> {
    pub service_access_points: &'c mut [ServiceAccessPoint],
}

impl<'c> PacketReception<'c> {
    /// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
    pub fn new(service_access_points: &'c mut [ServiceAccessPoint]) -> Self {
        Self { service_access_points }
    }

    /// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
    pub fn receive_sync<'a, User, UserError>(&mut self, buffer: &'a [u8], user: &mut User) -> Result<(), PacketReceptionError<core::convert::Infallible, UserError>>
    where
        User: SyncSender<PacketIndication<'a>, Error = UserError> + SyncSender<OctetStringIndication<'a>, Error = UserError>,
    {
        let packet_reception_delivery = match self.demultiplex(buffer) {
            Ok(packet_reception_delivery) => packet_reception_delivery,
            Err(packet_reception_error) => return Err(packet_reception_error),
        };

        deliver_sync(packet_reception_delivery, user)
    }

    /// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
    pub async fn receive_async<'a, User, UserError>(&mut self, buffer: &'a [u8], user: &mut User) -> Result<(), PacketReceptionError<core::convert::Infallible, UserError>>
    where
        User: AsyncSender<PacketIndication<'a>, Error = UserError> + AsyncSender<OctetStringIndication<'a>, Error = UserError>,
    {
        let packet_reception_delivery = match self.demultiplex(buffer) {
            Ok(packet_reception_delivery) => packet_reception_delivery,
            Err(packet_reception_error) => return Err(packet_reception_error),
        };

        deliver_async(packet_reception_delivery, user).await
    }

    /// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
    pub fn receive_from_sync<'a, Receiver, User, UserError>(&mut self, receiver: &mut Receiver, buffer: &'a mut [u8], user: &mut User) -> Result<(), PacketReceptionError<Receiver::Error, UserError>>
    where
        Receiver: SyncReceiver,
        User: SyncSender<PacketIndication<'a>, Error = UserError> + SyncSender<OctetStringIndication<'a>, Error = UserError>,
    {
        let space_packet_length = match receiver.receive(buffer) {
            Ok(space_packet_length) => space_packet_length,
            Err(receiver_error) => return Err(PacketReceptionError::ReceiverError(receiver_error)),
        };

        let space_packet = match received_space_packet(buffer, space_packet_length) {
            Ok(space_packet) => space_packet,
            Err(packet_reception_error) => return Err(packet_reception_error),
        };

        let packet_reception_delivery = match self.demultiplex(space_packet) {
            Ok(packet_reception_delivery) => packet_reception_delivery,
            Err(packet_reception_error) => return Err(packet_reception_error),
        };

        deliver_sync(packet_reception_delivery, user)
    }

    /// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
    pub async fn receive_from_async<'a, Receiver, User, UserError>(&mut self, receiver: &mut Receiver, buffer: &'a mut [u8], user: &mut User) -> Result<(), PacketReceptionError<Receiver::Error, UserError>>
    where
        Receiver: AsyncReceiver,
        User: AsyncSender<PacketIndication<'a>, Error = UserError> + AsyncSender<OctetStringIndication<'a>, Error = UserError>,
    {
        let space_packet_length = match receiver.receive(buffer).await {
            Ok(space_packet_length) => space_packet_length,
            Err(receiver_error) => return Err(PacketReceptionError::ReceiverError(receiver_error)),
        };

        let space_packet = match received_space_packet(buffer, space_packet_length) {
            Ok(space_packet) => space_packet,
            Err(packet_reception_error) => return Err(packet_reception_error),
        };

        let packet_reception_delivery = match self.demultiplex(space_packet) {
            Ok(packet_reception_delivery) => packet_reception_delivery,
            Err(packet_reception_error) => return Err(packet_reception_error),
        };

        deliver_async(packet_reception_delivery, user).await
    }

    /// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
    fn demultiplex<'a, ReceiverError, UserError>(&mut self, buffer: &'a [u8]) -> Result<PacketReceptionDelivery<'a>, PacketReceptionError<ReceiverError, UserError>> {
        let space_packet = match SpacePacket::new(buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => return Err(PacketReceptionError::SpacePacketError(space_packet_error)),
        };

        if let Err(space_packet_error) = space_packet.validate() {
            return Err(PacketReceptionError::SpacePacketError(space_packet_error));
        }

        let application_process_identifier = space_packet.packet_primary_header.packet_identification().application_process_identifier();

        let service_access_point = match self.service_access_points.iter_mut().find(|service_access_point| service_access_point.application_process_identifier() == application_process_identifier) {
            Some(service_access_point) => service_access_point,
            None => return Err(PacketReceptionError::UnmanagedApplicationProcessIdentifier(application_process_identifier)),
        };

        match service_access_point {
            ServiceAccessPoint::PacketService { .. } => {
                match PacketIndication::new(space_packet, application_process_identifier, None) {
                    Ok(packet_indication) => Ok(PacketReceptionDelivery::PacketIndication(packet_indication)),
                    Err(packet_service_error) => Err(PacketReceptionError::PacketServiceError(packet_service_error)),
                }
            },
            ServiceAccessPoint::OctetStringService { packet_extraction, .. } => {
                match packet_extraction.extract(&space_packet) {
                    Ok(octet_string_indication) => Ok(PacketReceptionDelivery::OctetStringIndication(octet_string_indication)),
                    Err(packet_extraction_error) => Err(PacketReceptionError::PacketExtractionError(packet_extraction_error)),
                }
            },
        }
    }
}

/// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
fn received_space_packet<ReceiverError, UserError>(buffer: &mut [u8], space_packet_length: usize) -> Result<&[u8], PacketReceptionError<ReceiverError, UserError>> {
    if space_packet_length > buffer.len() {
        return Err(PacketReceptionError::InvalidReceivedLength);
    }

    let buffer: &[u8] = buffer;

    let space_packet_start = 0usize;
    let space_packet_end = space_packet_start + space_packet_length;

    Ok(&buffer[space_packet_start..space_packet_end])
}

/// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
fn deliver_sync<'a, ReceiverError, User, UserError>(packet_reception_delivery: PacketReceptionDelivery<'a>, user: &mut User) -> Result<(), PacketReceptionError<ReceiverError, UserError>>
where
    User: SyncSender<PacketIndication<'a>, Error = UserError> + SyncSender<OctetStringIndication<'a>, Error = UserError>,
{
    let result = match packet_reception_delivery {
        PacketReceptionDelivery::PacketIndication(packet_indication) => SyncSender::<PacketIndication<'a>>::send(user, &packet_indication),
        PacketReceptionDelivery::OctetStringIndication(octet_string_indication) => SyncSender::<OctetStringIndication<'a>>::send(user, &octet_string_indication),
    };

    match result {
        Ok(()) => Ok(()),
        Err(user_error) => Err(PacketReceptionError::UserError(user_error)),
    }
}

/// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
async fn deliver_async<'a, ReceiverError, User, UserError>(packet_reception_delivery: PacketReceptionDelivery<'a>, user: &mut User) -> Result<(), PacketReceptionError<ReceiverError, UserError>>
where
    User: AsyncSender<PacketIndication<'a>, Error = UserError> + AsyncSender<OctetStringIndication<'a>, Error = UserError>,
{
    let result = match packet_reception_delivery {
        PacketReceptionDelivery::PacketIndication(packet_indication) => AsyncSender::<PacketIndication<'a>>::send(user, &packet_indication).await,
        PacketReceptionDelivery::OctetStringIndication(octet_string_indication) => AsyncSender::<OctetStringIndication<'a>>::send(user, &octet_string_indication).await,
    };

    match result {
        Ok(()) => Ok(()),
        Err(user_error) => Err(PacketReceptionError::UserError(user_error)),
    }
}

#[cfg(test)]
mod test {
    use core::convert::Infallible;
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::ServiceAccessPoint;
    use crate::function::packet_extraction::packet_extraction::PacketExtraction;
    use crate::function::packet_reception::PacketReceptionError;
    use crate::function::packet_reception::packet_reception::PacketReception;
    use crate::protocol_data_unit::space_packet::SpacePacketError;
    use crate::service::octet_string_service::DataLossIndicator;
    use crate::service::octet_string_service::octet_string_indication::OctetStringIndication;
    use crate::service::packet_service::packet_indication::PacketIndication;

    #[derive(Default)]
    struct RecordingUser {
        packet_indications: usize,
        octet_string_indications: usize,
        application_process_identifier: Option<u16>,
        length: usize,
        data_loss_indicator: Option<DataLossIndicator>,
    }

    impl<'a> SyncSender<PacketIndication<'a>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, packet_indication: &PacketIndication<'a>) -> Result<(), Self::Error> {
            self.packet_indications += 1;
            self.application_process_identifier = Some(packet_indication.application_process_identifier);
            self.length = packet_indication.space_packet.buffer.len();

            Ok(())
        }
    }

    impl<'a> SyncSender<OctetStringIndication<'a>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, octet_string_indication: &OctetStringIndication<'a>) -> Result<(), Self::Error> {
            self.octet_string_indications += 1;
            self.application_process_identifier = Some(octet_string_indication.application_process_identifier);
            self.length = octet_string_indication.octet_string.buffer.len();
            self.data_loss_indicator = octet_string_indication.data_loss_indicator;

            Ok(())
        }
    }

    impl<'a> AsyncSender<PacketIndication<'a>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, packet_indication: &PacketIndication<'a>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::<PacketIndication<'a>>::send(self, packet_indication);

            async move { result }
        }
    }

    impl<'a> AsyncSender<OctetStringIndication<'a>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, octet_string_indication: &OctetStringIndication<'a>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::<OctetStringIndication<'a>>::send(self, octet_string_indication);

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

    fn service_access_points() -> [ServiceAccessPoint; 2] {
        [
            ServiceAccessPoint::PacketService {
                application_process_identifier: 0x123,
            },
            ServiceAccessPoint::OctetStringService {
                application_process_identifier: 0x124,
                packet_extraction: PacketExtraction::new(true),
            },
        ]
    }

    #[test]
    fn passes_packet_indication_to_packet_service_user() {
        let mut service_access_points = service_access_points();
        let mut packet_reception = PacketReception::new(&mut service_access_points);
        let mut user = RecordingUser::default();
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        if let Err(packet_reception_error) = packet_reception.receive_sync(&buffer, &mut user) {
            panic!("packet reception failed: {:?}", packet_reception_error);
        }

        assert_eq!(user.packet_indications, 1);
        assert_eq!(user.application_process_identifier, Some(0x123));
        assert_eq!(user.length, 8);
    }

    #[test]
    fn passes_octet_string_indication_to_octet_string_service_user() {
        let mut service_access_points = service_access_points();
        let mut packet_reception = PacketReception::new(&mut service_access_points);
        let mut user = RecordingUser::default();
        let buffer = [0x09, 0x24, 0xC0, 0x00, 0x00, 0x02, 0x11, 0x22, 0xAA];

        if let Err(packet_reception_error) = packet_reception.receive_sync(&buffer, &mut user) {
            panic!("packet reception failed: {:?}", packet_reception_error);
        }

        assert_eq!(user.octet_string_indications, 1);
        assert_eq!(user.application_process_identifier, Some(0x124));
        assert_eq!(user.length, 3);
        assert_eq!(user.data_loss_indicator, Some(DataLossIndicator::NoDataLost));
    }

    #[test]
    fn maintains_packet_extraction_per_service_access_point() {
        let mut service_access_points = service_access_points();
        let mut packet_reception = PacketReception::new(&mut service_access_points);
        let mut user = RecordingUser::default();

        assert!(packet_reception.receive_sync(&[0x01, 0x24, 0xC0, 0x00, 0x00, 0x00, 0xDE], &mut user).is_ok());
        assert!(packet_reception.receive_sync(&[0x01, 0x24, 0xC0, 0x02, 0x00, 0x00, 0xDE], &mut user).is_ok());

        assert_eq!(user.data_loss_indicator, Some(DataLossIndicator::DataLost));
    }

    #[test]
    fn passes_indications_asynchronously() {
        let mut service_access_points = service_access_points();
        let mut packet_reception = PacketReception::new(&mut service_access_points);
        let mut user = RecordingUser::default();
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        if let Err(packet_reception_error) = block_on(packet_reception.receive_async(&buffer, &mut user)) {
            panic!("packet reception failed: {:?}", packet_reception_error);
        }

        assert_eq!(user.packet_indications, 1);
    }

    #[test]
    fn rejects_unmanaged_application_process_identifier() {
        let mut service_access_points = service_access_points();
        let mut packet_reception = PacketReception::new(&mut service_access_points);
        let mut user = RecordingUser::default();
        let buffer = [0x07, 0xFF, 0xC0, 0x00, 0x00, 0x00, 0x55];

        assert_eq!(packet_reception.receive_sync(&buffer, &mut user).err(), Some(PacketReceptionError::UnmanagedApplicationProcessIdentifier(0x7FF)));
        assert_eq!(user.packet_indications + user.octet_string_indications, 0);
    }

    #[test]
    fn rejects_invalid_space_packet() {
        let mut service_access_points = service_access_points();
        let mut packet_reception = PacketReception::new(&mut service_access_points);
        let mut user = RecordingUser::default();
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x05, 0xDE];

        assert_eq!(packet_reception.receive_sync(&buffer, &mut user).err(), Some(PacketReceptionError::SpacePacketError(SpacePacketError::PacketDataLengthMismatch)));
    }
}
