pub use crate::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
pub use crate::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;
pub use crate::service::receiving_end::ReceivingEndError;

use ccsds_io_rs::async_receiver::AsyncReceiver;
use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_receiver::SyncReceiver;
use ccsds_io_rs::sync_sender::SyncSender;

/// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'c, SpaceDataLinkProtocolChannel> {
    pub de_encapsulation_function: DeEncapsulationFunction<'c, SpaceDataLinkProtocolChannel>,
}

impl<'c, SpaceDataLinkProtocolChannel: PartialEq> ReceivingEnd<'c, SpaceDataLinkProtocolChannel> {
    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(de_encapsulation_function: DeEncapsulationFunction<'c, SpaceDataLinkProtocolChannel>) -> Self {
        Self { de_encapsulation_function }
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn receive_sync<'a, User, UserError>(&self, buffer: &'a [u8], space_data_link_protocol_channel: SpaceDataLinkProtocolChannel, user: &mut User) -> Result<(), ReceivingEndError<UserError>>
    where
        User: SyncSender<EncapsulationIndication<'a, SpaceDataLinkProtocolChannel>, Error = UserError>,
    {
        let encapsulation_indication = match self.de_encapsulation_function.de_encapsulate(buffer, space_data_link_protocol_channel) {
            Ok(Some(encapsulation_indication)) => encapsulation_indication,
            Ok(None) => return Ok(()),
            Err(de_encapsulation_function_error) => return Err(ReceivingEndError::DeEncapsulationFunctionError(de_encapsulation_function_error)),
        };

        match user.send(&encapsulation_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive_async<'a, User, UserError>(&self, buffer: &'a [u8], space_data_link_protocol_channel: SpaceDataLinkProtocolChannel, user: &mut User) -> Result<(), ReceivingEndError<UserError>>
    where
        User: AsyncSender<EncapsulationIndication<'a, SpaceDataLinkProtocolChannel>, Error = UserError>,
    {
        let encapsulation_indication = match self.de_encapsulation_function.de_encapsulate(buffer, space_data_link_protocol_channel) {
            Ok(Some(encapsulation_indication)) => encapsulation_indication,
            Ok(None) => return Ok(()),
            Err(de_encapsulation_function_error) => return Err(ReceivingEndError::DeEncapsulationFunctionError(de_encapsulation_function_error)),
        };

        match user.send(&encapsulation_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn receive_from_sync<'a, Receiver, User, UserError>(&self, receiver: &mut Receiver, buffer: &'a mut [u8], space_data_link_protocol_channel: SpaceDataLinkProtocolChannel, user: &mut User) -> Result<(), ReceivingEndError<UserError, Receiver::Error>>
    where
        Receiver: SyncReceiver,
        User: SyncSender<EncapsulationIndication<'a, SpaceDataLinkProtocolChannel>, Error = UserError>,
    {
        let encapsulation_packet_length = match receiver.receive(buffer) {
            Ok(encapsulation_packet_length) => encapsulation_packet_length,
            Err(receiver_error) => return Err(ReceivingEndError::ReceiverError(receiver_error)),
        };

        let encapsulation_packet = match received_encapsulation_packet(buffer, encapsulation_packet_length) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(receiving_end_error) => return Err(receiving_end_error),
        };

        let encapsulation_indication = match self.de_encapsulation_function.de_encapsulate(encapsulation_packet, space_data_link_protocol_channel) {
            Ok(Some(encapsulation_indication)) => encapsulation_indication,
            Ok(None) => return Ok(()),
            Err(de_encapsulation_function_error) => return Err(ReceivingEndError::DeEncapsulationFunctionError(de_encapsulation_function_error)),
        };

        match user.send(&encapsulation_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive_from_async<'a, Receiver, User, UserError>(&self, receiver: &mut Receiver, buffer: &'a mut [u8], space_data_link_protocol_channel: SpaceDataLinkProtocolChannel, user: &mut User) -> Result<(), ReceivingEndError<UserError, Receiver::Error>>
    where
        Receiver: AsyncReceiver,
        User: AsyncSender<EncapsulationIndication<'a, SpaceDataLinkProtocolChannel>, Error = UserError>,
    {
        let encapsulation_packet_length = match receiver.receive(buffer).await {
            Ok(encapsulation_packet_length) => encapsulation_packet_length,
            Err(receiver_error) => return Err(ReceivingEndError::ReceiverError(receiver_error)),
        };

        let encapsulation_packet = match received_encapsulation_packet(buffer, encapsulation_packet_length) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(receiving_end_error) => return Err(receiving_end_error),
        };

        let encapsulation_indication = match self.de_encapsulation_function.de_encapsulate(encapsulation_packet, space_data_link_protocol_channel) {
            Ok(Some(encapsulation_indication)) => encapsulation_indication,
            Ok(None) => return Ok(()),
            Err(de_encapsulation_function_error) => return Err(ReceivingEndError::DeEncapsulationFunctionError(de_encapsulation_function_error)),
        };

        match user.send(&encapsulation_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(ReceivingEndError::UserError(user_error)),
        }
    }
}

/// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
fn received_encapsulation_packet<UserError, ReceiverError>(buffer: &mut [u8], encapsulation_packet_length: usize) -> Result<&[u8], ReceivingEndError<UserError, ReceiverError>> {
    if encapsulation_packet_length > buffer.len() {
        return Err(ReceivingEndError::InvalidReceivedLength);
    }

    let buffer: &[u8] = buffer;

    let encapsulation_packet_start = 0usize;
    let encapsulation_packet_end = encapsulation_packet_start + encapsulation_packet_length;

    Ok(&buffer[encapsulation_packet_start..encapsulation_packet_end])
}

#[cfg(test)]
mod test {
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::async_receiver::AsyncReceiver;
    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_receiver::SyncReceiver;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::ServiceAccessPoint;
    use crate::function::de_encapsulation_function::DeEncapsulationFunctionError;
    use crate::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
    use crate::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;

    const SERVICE_ACCESS_POINTS: [ServiceAccessPoint<u16>; 1] = [ServiceAccessPoint {
        space_data_link_protocol_channel: 7,
        encapsulation_protocol_identifier: 0b010,
        encapsulation_protocol_identifier_extension: None,
    }];

    #[derive(Default)]
    struct RecordingUser {
        encapsulation_indications: usize,
        data_unit_length: usize,
        failing: bool,
    }

    impl RecordingUser {
        fn record(&mut self, encapsulation_indication: &EncapsulationIndication<'_, u16>) -> Result<(), ()> {
            if self.failing {
                return Err(());
            }

            self.encapsulation_indications += 1;
            self.data_unit_length = encapsulation_indication.data_unit.buffer.len();

            Ok(())
        }
    }

    impl<'a> SyncSender<EncapsulationIndication<'a, u16>> for RecordingUser {
        type Error = ();

        fn send(&mut self, encapsulation_indication: &EncapsulationIndication<'a, u16>) -> Result<(), Self::Error> {
            self.record(encapsulation_indication)
        }
    }

    impl<'a> AsyncSender<EncapsulationIndication<'a, u16>> for RecordingUser {
        type Error = ();

        fn send(&mut self, encapsulation_indication: &EncapsulationIndication<'a, u16>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = self.record(encapsulation_indication);

            async move { result }
        }
    }

    struct LengthReceiver {
        length: usize,
    }

    impl SyncReceiver for LengthReceiver {
        type Error = ();

        fn receive(&mut self, _buffer: &mut [u8]) -> Result<usize, Self::Error> {
            Ok(self.length)
        }
    }

    impl AsyncReceiver for LengthReceiver {
        type Error = ();

        fn receive(&mut self, _buffer: &mut [u8]) -> impl Future<Output = Result<usize, Self::Error>> {
            let length = self.length;

            async move { Ok(length) }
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

    #[test]
    fn delivers_encapsulation_indication() {
        let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS));
        let mut user = RecordingUser::default();

        assert_eq!(receiving_end.receive_sync(&[0b1110_1001, 0x04, 0xDE, 0xAD], 7, &mut user), Ok(()));
        assert_eq!(block_on(receiving_end.receive_async(&[0b1110_1001, 0x03, 0xDE], 7, &mut user)), Ok(()));
        assert_eq!(user.encapsulation_indications, 2);
        assert_eq!(user.data_unit_length, 1);
    }

    #[test]
    fn discards_idle_packets() {
        let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS));
        let mut user = RecordingUser::default();

        assert_eq!(receiving_end.receive_sync(&[0b1110_0000], 7, &mut user), Ok(()));
        assert_eq!(user.encapsulation_indications, 0);
    }

    #[test]
    fn returns_de_encapsulation_function_error() {
        let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS));
        let mut user = RecordingUser::default();

        assert_eq!(receiving_end.receive_sync(&[0b1110_1001, 0x03, 0xAA], 8, &mut user), Err(ReceivingEndError::DeEncapsulationFunctionError(DeEncapsulationFunctionError::UnmanagedServiceAccessPoint)));
    }

    #[test]
    fn returns_user_error() {
        let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS));
        let mut user = RecordingUser {
            failing: true,
            ..RecordingUser::default()
        };

        assert_eq!(receiving_end.receive_sync(&[0b1110_1001, 0x03, 0xAA], 7, &mut user), Err(ReceivingEndError::UserError(())));
        assert_eq!(block_on(receiving_end.receive_async(&[0b1110_1001, 0x03, 0xAA], 7, &mut user)), Err(ReceivingEndError::UserError(())));
    }

    #[test]
    fn rejects_invalid_received_length() {
        let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS));
        let mut user = RecordingUser::default();
        let mut buffer = [0u8; 4];

        assert_eq!(receiving_end.receive_from_sync(&mut LengthReceiver { length: 5 }, &mut buffer, 7, &mut user), Err(ReceivingEndError::InvalidReceivedLength));
        assert_eq!(block_on(receiving_end.receive_from_async(&mut LengthReceiver { length: 5 }, &mut buffer, 7, &mut user)), Err(ReceivingEndError::InvalidReceivedLength));
    }
}
