pub use crate::function::PacketServiceRequest;
pub use crate::function::encapsulation_function::encapsulation_function::EncapsulationFunction;
pub use crate::service::sending_end::SendingEndError;
pub use crate::service::encapsulation_service::encapsulation_request::EncapsulationRequest;

use ccsds_io_rs::sender::Sender;

/// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
pub struct SendingEnd<'b, 'c, LowerLayer> {
    pub encapsulation_function: EncapsulationFunction<'c>,
    pub sender: LowerLayer,
    pub buffer: &'b mut [u8],
}

impl<'b, 'c, LowerLayer> SendingEnd<'b, 'c, LowerLayer> {
    /// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
    pub fn new(encapsulation_function: EncapsulationFunction<'c>, sender: LowerLayer, buffer: &'b mut [u8]) -> Self {
        Self {
            encapsulation_function,
            sender,
            buffer,
        }
    }
}

impl<'b, 'c, 'r, LowerLayer, SenderError, SpaceDataLinkProtocolChannel> Sender<EncapsulationRequest<'r, SpaceDataLinkProtocolChannel>> for SendingEnd<'b, 'c, LowerLayer>
where
    LowerLayer: for<'p> Sender<PacketServiceRequest<'p, SpaceDataLinkProtocolChannel>, Error = SenderError>,
{
    type Error = SendingEndError<SenderError>;

    /// CCSDS 133.1-B-3 - 3.3.2.4 Effect on Receipt
    async fn send(&mut self, encapsulation_request: &EncapsulationRequest<'r, SpaceDataLinkProtocolChannel>) -> Result<(), Self::Error> {
        let encapsulation_packet = match self.encapsulation_function.encapsulate(encapsulation_request, &mut *self.buffer) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(encapsulation_function_error) => return Err(SendingEndError::EncapsulationFunctionError(encapsulation_function_error)),
        };

        let packet_service_request = PacketServiceRequest {
            encapsulation_packet,
            space_data_link_protocol_channel: &encapsulation_request.space_data_link_protocol_channel,
        };

        match self.sender.send(&packet_service_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(SendingEndError::SenderError(sender_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::sender::Sender;

    use crate::function::PacketServiceRequest;
    use crate::function::encapsulation_function::EncapsulationFunctionError;
    use crate::function::encapsulation_function::encapsulation_function::EncapsulationFunction;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
    use crate::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service_data_unit::data_unit::data_unit::DataUnit;

    const VALID_ENCAPSULATION_PROTOCOL_IDENTIFIERS: [u8; 1] = [0b010];

    #[derive(Default)]
    struct RecordingSender {
        packet_service_requests: usize,
        encapsulation_packet_length: usize,
        failing: bool,
    }

    impl RecordingSender {
        fn record(&mut self, packet_service_request: &PacketServiceRequest<'_, u16>) -> Result<(), ()> {
            if self.failing {
                return Err(());
            }

            self.packet_service_requests += 1;
            self.encapsulation_packet_length = packet_service_request.encapsulation_packet.buffer.len();

            Ok(())
        }
    }

    impl<'p> Sender<PacketServiceRequest<'p, u16>> for RecordingSender {
        type Error = ();

        async fn send(&mut self, packet_service_request: &PacketServiceRequest<'p, u16>) -> Result<(), Self::Error> {
            self.record(packet_service_request)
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

    fn sending_end(sender: RecordingSender, buffer: &mut [u8]) -> SendingEnd<'_, 'static, RecordingSender> {
        let encapsulation_function = match EncapsulationFunction::new(LengthOfLength::OneOctet, 1, 4, &VALID_ENCAPSULATION_PROTOCOL_IDENTIFIERS, &[]) {
            Ok(encapsulation_function) => encapsulation_function,
            Err(encapsulation_function_error) => panic!("invalid encapsulation function: {:?}", encapsulation_function_error),
        };

        SendingEnd::new(encapsulation_function, sender, buffer)
    }

    fn encapsulation_request(buffer: &[u8]) -> EncapsulationRequest<'_, u16> {
        let data_unit = match DataUnit::new(buffer) {
            Ok(data_unit) => data_unit,
            Err(data_unit_error) => panic!("invalid data unit: {:?}", data_unit_error),
        };

        match EncapsulationRequest::new(data_unit, 7, 0b010, None, None) {
            Ok(encapsulation_request) => encapsulation_request,
            Err(encapsulation_service_error) => panic!("invalid encapsulation request: {:?}", encapsulation_service_error),
        }
    }

    #[test]
    fn sends_encapsulation_packet() {
        let mut buffer = [0u8; 16];
        let mut sending_end = sending_end(RecordingSender::default(), &mut buffer);

        assert_eq!(block_on(sending_end.send(&encapsulation_request(&[0xAA, 0xBB]))), Ok(()));
        assert_eq!(block_on(sending_end.send(&encapsulation_request(&[0xCC]))), Ok(()));
        assert_eq!(sending_end.sender.packet_service_requests, 2);
        assert_eq!(sending_end.sender.encapsulation_packet_length, 3);
    }

    #[test]
    fn rejects_invalid_data_unit_length() {
        let mut buffer = [0u8; 16];
        let mut sending_end = sending_end(RecordingSender::default(), &mut buffer);

        assert_eq!(block_on(sending_end.send(&encapsulation_request(&[0u8; 5]))), Err(SendingEndError::EncapsulationFunctionError(EncapsulationFunctionError::InvalidDataUnitLength)));
        assert_eq!(sending_end.sender.packet_service_requests, 0);
    }

    #[test]
    fn returns_sender_error() {
        let mut buffer = [0u8; 16];
        let sender = RecordingSender {
            failing: true,
            ..RecordingSender::default()
        };
        let mut sending_end = sending_end(sender, &mut buffer);

        assert_eq!(block_on(sending_end.send(&encapsulation_request(&[0xAA]))), Err(SendingEndError::SenderError(())));
    }
}
