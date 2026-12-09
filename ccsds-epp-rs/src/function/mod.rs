pub mod encapsulation_function;
pub mod de_encapsulation_function;

use crate::protocol_data_unit::encapsulation_packet::encapsulation_packet::EncapsulationPacket;

/// CCSDS 133.1-B-3 - 2.3 Addressing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceAccessPoint<SpaceDataLinkProtocolChannel> {
    pub space_data_link_protocol_channel: SpaceDataLinkProtocolChannel,
    pub encapsulation_protocol_identifier: u8,
    pub encapsulation_protocol_identifier_extension: Option<u8>,
}

/// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
pub struct PacketServiceRequest<'p, SpaceDataLinkProtocolChannel> {
    pub encapsulation_packet: EncapsulationPacket<'p>,
    pub space_data_link_protocol_channel: &'p SpaceDataLinkProtocolChannel,
}

#[cfg(test)]
mod test {
    use core::convert::Infallible;
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::async_receiver::AsyncReceiver;
    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_receiver::SyncReceiver;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::PacketServiceRequest;
    use crate::function::ServiceAccessPoint;
    use crate::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
    use crate::function::encapsulation_function::encapsulation_function::EncapsulationFunction;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
    use crate::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;
    use crate::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
    use crate::service::encapsulation_service::encapsulation_service_provider::EncapsulationServiceProvider;
    use crate::service_data_unit::data_unit::data_unit::DataUnit;

    const LOOPBACK_LENGTH: usize = 64;
    const SPACE_DATA_LINK_PROTOCOL_CHANNEL: u16 = 0x2A;
    const VALID_ENCAPSULATION_PROTOCOL_IDENTIFIERS: [u8; 2] = [0b010, 0b110];
    const VALID_EXTENDED_ENCAPSULATION_PROTOCOL_IDENTIFIERS: [u8; 1] = [0b0011];

    struct Loopback {
        buffer: [u8; LOOPBACK_LENGTH],
        length: usize,
        space_data_link_protocol_channel: Option<u16>,
    }

    impl Loopback {
        fn new() -> Self {
            Self {
                buffer: [0u8; LOOPBACK_LENGTH],
                length: 0,
                space_data_link_protocol_channel: None,
            }
        }

        fn store(&mut self, packet_service_request: &PacketServiceRequest<'_, u16>) {
            let buffer = packet_service_request.encapsulation_packet.buffer;
            let stored_start = 0usize;
            let stored_end = stored_start + buffer.len();

            self.buffer[stored_start..stored_end].copy_from_slice(buffer);
            self.length = buffer.len();
            self.space_data_link_protocol_channel = Some(*packet_service_request.space_data_link_protocol_channel);
        }

        fn load(&mut self, buffer: &mut [u8]) -> usize {
            let loaded_start = 0usize;
            let loaded_end = loaded_start + self.length;

            buffer[loaded_start..loaded_end].copy_from_slice(&self.buffer[loaded_start..loaded_end]);

            self.length
        }
    }

    impl<'p> SyncSender<PacketServiceRequest<'p, u16>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, packet_service_request: &PacketServiceRequest<'p, u16>) -> Result<(), Self::Error> {
            self.store(packet_service_request);

            Ok(())
        }
    }

    impl<'p> AsyncSender<PacketServiceRequest<'p, u16>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, packet_service_request: &PacketServiceRequest<'p, u16>) -> impl Future<Output = Result<(), Self::Error>> {
            self.store(packet_service_request);

            async { Ok(()) }
        }
    }

    impl SyncReceiver for Loopback {
        type Error = Infallible;

        fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
            Ok(self.load(buffer))
        }
    }

    impl AsyncReceiver for Loopback {
        type Error = Infallible;

        fn receive(&mut self, buffer: &mut [u8]) -> impl Future<Output = Result<usize, Self::Error>> {
            let length = self.load(buffer);

            async move { Ok(length) }
        }
    }

    struct RecordingUser {
        buffer: [u8; LOOPBACK_LENGTH],
        length: usize,
        space_data_link_protocol_channel: Option<u16>,
        encapsulation_protocol_identifier: Option<u8>,
        encapsulation_protocol_identifier_extension: Option<u8>,
    }

    impl RecordingUser {
        fn new() -> Self {
            Self {
                buffer: [0u8; LOOPBACK_LENGTH],
                length: 0,
                space_data_link_protocol_channel: None,
                encapsulation_protocol_identifier: None,
                encapsulation_protocol_identifier_extension: None,
            }
        }
    }

    impl<'a> SyncSender<EncapsulationIndication<'a, u16>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, encapsulation_indication: &EncapsulationIndication<'a, u16>) -> Result<(), Self::Error> {
            let data_unit = encapsulation_indication.data_unit.buffer;
            let data_unit_start = 0usize;
            let data_unit_end = data_unit_start + data_unit.len();

            self.buffer[data_unit_start..data_unit_end].copy_from_slice(data_unit);
            self.length = data_unit.len();
            self.space_data_link_protocol_channel = Some(encapsulation_indication.space_data_link_protocol_channel);
            self.encapsulation_protocol_identifier = Some(encapsulation_indication.encapsulation_protocol_identifier);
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

    fn encapsulation_service_provider(length_of_length: LengthOfLength, encapsulation_buffer: &mut [u8]) -> EncapsulationServiceProvider<'_, 'static, Loopback> {
        let encapsulation_function = match EncapsulationFunction::new(length_of_length, 1, 32, &VALID_ENCAPSULATION_PROTOCOL_IDENTIFIERS, &VALID_EXTENDED_ENCAPSULATION_PROTOCOL_IDENTIFIERS) {
            Ok(encapsulation_function) => encapsulation_function,
            Err(encapsulation_function_error) => panic!("invalid encapsulation function: {:?}", encapsulation_function_error),
        };

        EncapsulationServiceProvider::new(encapsulation_function, Loopback::new(), encapsulation_buffer)
    }

    fn encapsulation_request(buffer: &[u8], encapsulation_protocol_identifier: u8, encapsulation_protocol_identifier_extension: Option<u8>) -> EncapsulationRequest<'_, u16> {
        let data_unit = match DataUnit::new(buffer) {
            Ok(data_unit) => data_unit,
            Err(data_unit_error) => panic!("invalid data unit: {:?}", data_unit_error),
        };

        match EncapsulationRequest::new(data_unit, SPACE_DATA_LINK_PROTOCOL_CHANNEL, encapsulation_protocol_identifier, encapsulation_protocol_identifier_extension, None) {
            Ok(encapsulation_request) => encapsulation_request,
            Err(encapsulation_service_error) => panic!("invalid encapsulation request: {:?}", encapsulation_service_error),
        }
    }

    const SERVICE_ACCESS_POINTS: [ServiceAccessPoint<u16>; 2] = [
        ServiceAccessPoint {
            space_data_link_protocol_channel: SPACE_DATA_LINK_PROTOCOL_CHANNEL,
            encapsulation_protocol_identifier: 0b010,
            encapsulation_protocol_identifier_extension: None,
        },
        ServiceAccessPoint {
            space_data_link_protocol_channel: SPACE_DATA_LINK_PROTOCOL_CHANNEL,
            encapsulation_protocol_identifier: 0b110,
            encapsulation_protocol_identifier_extension: Some(0b0011),
        },
    ];

    #[test]
    fn transfers_data_unit_end_to_end_synchronously() {
        let mut encapsulation_buffer = [0u8; LOOPBACK_LENGTH];
        let mut reception_buffer = [0u8; LOOPBACK_LENGTH];
        let mut provider = encapsulation_service_provider(LengthOfLength::OneOctet, &mut encapsulation_buffer);
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);
        let mut user = RecordingUser::new();
        let data_unit = [0xDE, 0xAD, 0xBE, 0xEF];

        if let Err(provider_error) = SyncSender::send(&mut provider, &encapsulation_request(&data_unit, 0b010, None)) {
            panic!("encapsulation request failed: {:?}", provider_error);
        }

        let space_data_link_protocol_channel = match provider.sender.space_data_link_protocol_channel {
            Some(space_data_link_protocol_channel) => space_data_link_protocol_channel,
            None => panic!("missing space data link protocol channel"),
        };

        if let Err(de_encapsulation_function_error) = de_encapsulation_function.receive_from_sync(&mut provider.sender, &mut reception_buffer, space_data_link_protocol_channel, &mut user) {
            panic!("de-encapsulation failed: {:?}", de_encapsulation_function_error);
        }

        assert_eq!(&user.buffer[..user.length], &data_unit);
        assert_eq!(user.space_data_link_protocol_channel, Some(SPACE_DATA_LINK_PROTOCOL_CHANNEL));
        assert_eq!(user.encapsulation_protocol_identifier, Some(0b010));
        assert_eq!(user.encapsulation_protocol_identifier_extension, None);
    }

    #[test]
    fn transfers_data_unit_end_to_end_asynchronously() {
        let mut encapsulation_buffer = [0u8; LOOPBACK_LENGTH];
        let mut reception_buffer = [0u8; LOOPBACK_LENGTH];
        let mut provider = encapsulation_service_provider(LengthOfLength::FourOctets, &mut encapsulation_buffer);
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);
        let mut user = RecordingUser::new();
        let data_unit = [0x01, 0x02, 0x03];

        if let Err(provider_error) = block_on(AsyncSender::send(&mut provider, &encapsulation_request(&data_unit, 0b110, Some(0b0011)))) {
            panic!("encapsulation request failed: {:?}", provider_error);
        }

        let space_data_link_protocol_channel = match provider.sender.space_data_link_protocol_channel {
            Some(space_data_link_protocol_channel) => space_data_link_protocol_channel,
            None => panic!("missing space data link protocol channel"),
        };

        if let Err(de_encapsulation_function_error) = block_on(de_encapsulation_function.receive_from_async(&mut provider.sender, &mut reception_buffer, space_data_link_protocol_channel, &mut user)) {
            panic!("de-encapsulation failed: {:?}", de_encapsulation_function_error);
        }

        assert_eq!(&user.buffer[..user.length], &data_unit);
        assert_eq!(user.encapsulation_protocol_identifier, Some(0b110));
        assert_eq!(user.encapsulation_protocol_identifier_extension, Some(0b0011));
    }
}
