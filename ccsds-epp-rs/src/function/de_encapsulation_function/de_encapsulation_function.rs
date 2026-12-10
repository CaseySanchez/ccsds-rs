pub use crate::function::ServiceAccessPoint;
pub use crate::function::de_encapsulation_function::DeEncapsulationFunctionError;
pub use crate::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;

use core::convert::Infallible;

use ccsds_io_rs::async_receiver::AsyncReceiver;
use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_receiver::SyncReceiver;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::protocol_data_unit::encapsulation_packet::encapsulation_packet::EncapsulationPacket;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use crate::service_data_unit::data_unit::data_unit::DataUnit;

/// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct DeEncapsulationFunction<'c, SpaceDataLinkProtocolChannel> {
    pub service_access_points: &'c [ServiceAccessPoint<SpaceDataLinkProtocolChannel>],
}

impl<'c, SpaceDataLinkProtocolChannel: PartialEq> DeEncapsulationFunction<'c, SpaceDataLinkProtocolChannel> {
    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(service_access_points: &'c [ServiceAccessPoint<SpaceDataLinkProtocolChannel>]) -> Self {
        Self { service_access_points }
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn receive_sync<'a, User, UserError>(&self, buffer: &'a [u8], space_data_link_protocol_channel: SpaceDataLinkProtocolChannel, user: &mut User) -> Result<(), DeEncapsulationFunctionError<Infallible, UserError>>
    where
        User: SyncSender<EncapsulationIndication<'a, SpaceDataLinkProtocolChannel>, Error = UserError>,
    {
        let encapsulation_indication = match self.de_encapsulate(buffer, space_data_link_protocol_channel) {
            Ok(Some(encapsulation_indication)) => encapsulation_indication,
            Ok(None) => return Ok(()),
            Err(de_encapsulation_function_error) => return Err(de_encapsulation_function_error),
        };

        match user.send(&encapsulation_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(DeEncapsulationFunctionError::UserError(user_error)),
        }
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive_async<'a, User, UserError>(&self, buffer: &'a [u8], space_data_link_protocol_channel: SpaceDataLinkProtocolChannel, user: &mut User) -> Result<(), DeEncapsulationFunctionError<Infallible, UserError>>
    where
        User: AsyncSender<EncapsulationIndication<'a, SpaceDataLinkProtocolChannel>, Error = UserError>,
    {
        let encapsulation_indication = match self.de_encapsulate(buffer, space_data_link_protocol_channel) {
            Ok(Some(encapsulation_indication)) => encapsulation_indication,
            Ok(None) => return Ok(()),
            Err(de_encapsulation_function_error) => return Err(de_encapsulation_function_error),
        };

        match user.send(&encapsulation_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(DeEncapsulationFunctionError::UserError(user_error)),
        }
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn receive_from_sync<'a, Receiver, User, UserError>(&self, receiver: &mut Receiver, buffer: &'a mut [u8], space_data_link_protocol_channel: SpaceDataLinkProtocolChannel, user: &mut User) -> Result<(), DeEncapsulationFunctionError<Receiver::Error, UserError>>
    where
        Receiver: SyncReceiver,
        User: SyncSender<EncapsulationIndication<'a, SpaceDataLinkProtocolChannel>, Error = UserError>,
    {
        let encapsulation_packet_length = match receiver.receive(buffer) {
            Ok(encapsulation_packet_length) => encapsulation_packet_length,
            Err(receiver_error) => return Err(DeEncapsulationFunctionError::ReceiverError(receiver_error)),
        };

        let encapsulation_packet = match received_encapsulation_packet(buffer, encapsulation_packet_length) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(de_encapsulation_function_error) => return Err(de_encapsulation_function_error),
        };

        let encapsulation_indication = match self.de_encapsulate(encapsulation_packet, space_data_link_protocol_channel) {
            Ok(Some(encapsulation_indication)) => encapsulation_indication,
            Ok(None) => return Ok(()),
            Err(de_encapsulation_function_error) => return Err(de_encapsulation_function_error),
        };

        match user.send(&encapsulation_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(DeEncapsulationFunctionError::UserError(user_error)),
        }
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive_from_async<'a, Receiver, User, UserError>(&self, receiver: &mut Receiver, buffer: &'a mut [u8], space_data_link_protocol_channel: SpaceDataLinkProtocolChannel, user: &mut User) -> Result<(), DeEncapsulationFunctionError<Receiver::Error, UserError>>
    where
        Receiver: AsyncReceiver,
        User: AsyncSender<EncapsulationIndication<'a, SpaceDataLinkProtocolChannel>, Error = UserError>,
    {
        let encapsulation_packet_length = match receiver.receive(buffer).await {
            Ok(encapsulation_packet_length) => encapsulation_packet_length,
            Err(receiver_error) => return Err(DeEncapsulationFunctionError::ReceiverError(receiver_error)),
        };

        let encapsulation_packet = match received_encapsulation_packet(buffer, encapsulation_packet_length) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(de_encapsulation_function_error) => return Err(de_encapsulation_function_error),
        };

        let encapsulation_indication = match self.de_encapsulate(encapsulation_packet, space_data_link_protocol_channel) {
            Ok(Some(encapsulation_indication)) => encapsulation_indication,
            Ok(None) => return Ok(()),
            Err(de_encapsulation_function_error) => return Err(de_encapsulation_function_error),
        };

        match user.send(&encapsulation_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(DeEncapsulationFunctionError::UserError(user_error)),
        }
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    fn de_encapsulate<'a, ReceiverError, UserError>(&self, buffer: &'a [u8], space_data_link_protocol_channel: SpaceDataLinkProtocolChannel) -> Result<Option<EncapsulationIndication<'a, SpaceDataLinkProtocolChannel>>, DeEncapsulationFunctionError<ReceiverError, UserError>> {
        let encapsulation_packet = match EncapsulationPacket::new(buffer) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(encapsulation_packet_error) => return Err(DeEncapsulationFunctionError::EncapsulationPacketError(encapsulation_packet_error)),
        };

        if let Err(encapsulation_packet_error) = encapsulation_packet.validate() {
            return Err(DeEncapsulationFunctionError::EncapsulationPacketError(encapsulation_packet_error));
        }

        let encapsulation_protocol_identifier = encapsulation_packet.packet_header.encapsulation_protocol_identifier();

        if encapsulation_protocol_identifier == ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE {
            return Ok(None);
        }

        let encapsulation_protocol_identifier_extension = if encapsulation_protocol_identifier == ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED {
            encapsulation_packet.packet_header.encapsulation_protocol_identifier_extension()
        } else {
            None
        };

        let service_access_point_found = self.service_access_points.iter().any(|service_access_point| {
            service_access_point.space_data_link_protocol_channel == space_data_link_protocol_channel && service_access_point.encapsulation_protocol_identifier == encapsulation_protocol_identifier && service_access_point.encapsulation_protocol_identifier_extension == encapsulation_protocol_identifier_extension
        });

        if !service_access_point_found {
            return Err(DeEncapsulationFunctionError::UnmanagedServiceAccessPoint);
        }

        let encapsulated_data_field = match encapsulation_packet.encapsulated_data_field {
            Some(encapsulated_data_field) => encapsulated_data_field.buffer,
            None => &[],
        };

        let data_unit = match DataUnit::new(encapsulated_data_field) {
            Ok(data_unit) => data_unit,
            Err(data_unit_error) => return Err(DeEncapsulationFunctionError::DataUnitError(data_unit_error)),
        };

        match EncapsulationIndication::new(data_unit, space_data_link_protocol_channel, encapsulation_protocol_identifier, encapsulation_protocol_identifier_extension) {
            Ok(encapsulation_indication) => Ok(Some(encapsulation_indication)),
            Err(encapsulation_service_error) => Err(DeEncapsulationFunctionError::EncapsulationServiceError(encapsulation_service_error)),
        }
    }
}

/// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
fn received_encapsulation_packet<ReceiverError, UserError>(buffer: &mut [u8], encapsulation_packet_length: usize) -> Result<&[u8], DeEncapsulationFunctionError<ReceiverError, UserError>> {
    if encapsulation_packet_length > buffer.len() {
        return Err(DeEncapsulationFunctionError::InvalidReceivedLength);
    }

    let buffer: &[u8] = buffer;

    let encapsulation_packet_start = 0usize;
    let encapsulation_packet_end = encapsulation_packet_start + encapsulation_packet_length;

    Ok(&buffer[encapsulation_packet_start..encapsulation_packet_end])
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
    use crate::function::de_encapsulation_function::DeEncapsulationFunctionError;
    use crate::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
    use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;
    use crate::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;

    #[derive(Default)]
    struct RecordingUser {
        encapsulation_indications: usize,
        data_unit_length: usize,
        encapsulation_protocol_identifier_extension: Option<u8>,
    }

    impl<'a> SyncSender<EncapsulationIndication<'a, u16>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, encapsulation_indication: &EncapsulationIndication<'a, u16>) -> Result<(), Self::Error> {
            self.encapsulation_indications += 1;
            self.data_unit_length = encapsulation_indication.data_unit.buffer.len();
            self.encapsulation_protocol_identifier_extension = encapsulation_indication.encapsulation_protocol_identifier_extension;

            Ok(())
        }
    }

    impl<'a> AsyncSender<EncapsulationIndication<'a, u16>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, encapsulation_indication: &EncapsulationIndication<'a, u16>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, encapsulation_indication);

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

    const SERVICE_ACCESS_POINTS: [ServiceAccessPoint<u16>; 2] = [
        ServiceAccessPoint {
            space_data_link_protocol_channel: 7,
            encapsulation_protocol_identifier: 0b010,
            encapsulation_protocol_identifier_extension: None,
        },
        ServiceAccessPoint {
            space_data_link_protocol_channel: 7,
            encapsulation_protocol_identifier: 0b110,
            encapsulation_protocol_identifier_extension: Some(0b0011),
        },
    ];

    #[test]
    fn delivers_data_unit_to_service_user() {
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);
        let mut user = RecordingUser::default();

        assert_eq!(de_encapsulation_function.receive_sync(&[0b1110_1001, 0x04, 0xDE, 0xAD], 7, &mut user), Ok(()));
        assert_eq!(user.encapsulation_indications, 1);
        assert_eq!(user.data_unit_length, 2);
    }

    #[test]
    fn delivers_data_unit_identified_by_extended_encapsulation_protocol_identifier() {
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);
        let mut user = RecordingUser::default();

        assert_eq!(block_on(de_encapsulation_function.receive_async(&[0b1111_1010, 0b0000_0011, 0x00, 0x05, 0xAA], 7, &mut user)), Ok(()));
        assert_eq!(user.encapsulation_indications, 1);
        assert_eq!(user.encapsulation_protocol_identifier_extension, Some(0b0011));
    }

    #[test]
    fn discards_idle_packets() {
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);
        let mut user = RecordingUser::default();

        assert_eq!(de_encapsulation_function.receive_sync(&[0b1110_0000], 7, &mut user), Ok(()));
        assert_eq!(de_encapsulation_function.receive_sync(&[0b1110_0001, 0x03, 0x00], 7, &mut user), Ok(()));
        assert_eq!(user.encapsulation_indications, 0);
    }

    #[test]
    fn rejects_unmanaged_service_access_point() {
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);
        let mut user = RecordingUser::default();

        assert_eq!(de_encapsulation_function.receive_sync(&[0b1110_1001, 0x03, 0xAA], 8, &mut user), Err(DeEncapsulationFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(de_encapsulation_function.receive_sync(&[0b1110_0101, 0x03, 0xAA], 7, &mut user), Err(DeEncapsulationFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(user.encapsulation_indications, 0);
    }

    #[test]
    fn rejects_invalid_encapsulation_packet() {
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);
        let mut user = RecordingUser::default();

        assert_eq!(de_encapsulation_function.receive_sync(&[0b1110_1001, 0x05, 0xAA], 7, &mut user), Err(DeEncapsulationFunctionError::EncapsulationPacketError(EncapsulationPacketError::PacketLengthMismatch)));
    }
}
