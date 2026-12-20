use ccsds_io_rs::deliver::Deliver;

pub use crate::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
pub use crate::service::sending_end::AsyncSendingEndError;
pub use crate::service::sending_end::sending_end::SendingEnd;

use crate::protocol_data_unit::encapsulation_packet::encapsulation_packet::EncapsulationPacket;

/// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
pub struct AsyncSendingEnd<'c, Lower> {
    sending_end: SendingEnd<'c>,
    lower: Lower,
}

impl<'c, Lower> AsyncSendingEnd<'c, Lower> {
    /// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
    pub fn new(sending_end: SendingEnd<'c>, lower: Lower) -> Self {
        Self { sending_end, lower }
    }

    pub fn sending_end(&self) -> &SendingEnd<'c> {
        &self.sending_end
    }

    pub fn sending_end_mut(&mut self) -> &mut SendingEnd<'c> {
        &mut self.sending_end
    }

    pub fn lower(&self) -> &Lower {
        &self.lower
    }

    pub fn lower_mut(&mut self) -> &mut Lower {
        &mut self.lower
    }

    /// CCSDS 133.1-B-3 - 3.3.2.4 Effect on Receipt
    pub async fn encapsulation_request<'b, DataUnitBuffer, SpaceDataLinkProtocolChannel>(&mut self, encapsulation_request: &EncapsulationRequest<DataUnitBuffer, SpaceDataLinkProtocolChannel>, buffer: &'b mut [u8]) -> Result<EncapsulationPacket<'b>, AsyncSendingEndError<Lower::Error>>
    where
        DataUnitBuffer: AsRef<[u8]>,
        Lower: for<'a> Deliver<(&'a [u8], &'a SpaceDataLinkProtocolChannel)>,
    {
        let encapsulation_packet = match self.sending_end.encapsulation_request(encapsulation_request, buffer) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(sending_end_error) => return Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        };

        if let Err(deliver_error) = self.lower.deliver((encapsulation_packet.buffer(), &encapsulation_request.space_data_link_protocol_channel)).await {
            return Err(AsyncSendingEndError::DeliverError(deliver_error));
        }

        Ok(encapsulation_packet)
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::test_support::block_on;

    use crate::function::encapsulation_function::EncapsulationFunctionError;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
    use crate::service::async_test::TestIoError;
    use crate::service::async_test::TestSpaceDataLinkProtocol;
    use crate::service::sending_end::AsyncSendingEndError;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::async_sending_end::AsyncSendingEnd;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service::test::SPACE_DATA_LINK_PROTOCOL_CHANNEL;
    use crate::service::test::encapsulation_function;
    use crate::service::test::encapsulation_request;

    #[test]
    fn delivers_encapsulation_packet() {
        let mut async_sending_end = AsyncSendingEnd::new(SendingEnd::new(encapsulation_function(LengthOfLength::OneOctet)), TestSpaceDataLinkProtocol::new());
        let mut buffer = [0u8; 16];

        match block_on(async_sending_end.encapsulation_request(&encapsulation_request(&[0xAA, 0xBB], 0b010, None), &mut buffer)) {
            Ok(encapsulation_packet) => assert_eq!(encapsulation_packet.buffer(), &[0b1110_1001, 0x04, 0xAA, 0xBB]),
            Err(async_sending_end_error) => panic!("encapsulation request failed: {:?}", async_sending_end_error),
        }

        assert_eq!(async_sending_end.lower().count, 1);
        assert_eq!(async_sending_end.lower().encapsulation_packet(0), &[0b1110_1001, 0x04, 0xAA, 0xBB]);
        assert_eq!(async_sending_end.lower().space_data_link_protocol_channels[0], SPACE_DATA_LINK_PROTOCOL_CHANNEL);
    }

    #[test]
    fn returns_sending_end_error_without_delivering() {
        let mut async_sending_end = AsyncSendingEnd::new(SendingEnd::new(encapsulation_function(LengthOfLength::OneOctet)), TestSpaceDataLinkProtocol::new());
        let mut buffer = [0u8; 64];

        assert_eq!(block_on(async_sending_end.encapsulation_request(&encapsulation_request(&[0u8; 33], 0b010, None), &mut buffer)).err(), Some(AsyncSendingEndError::SendingEndError(SendingEndError::EncapsulationFunctionError(EncapsulationFunctionError::InvalidDataUnitLength))));
        assert_eq!(async_sending_end.lower().count, 0);
    }

    #[test]
    fn returns_deliver_error() {
        let mut async_sending_end = AsyncSendingEnd::new(SendingEnd::new(encapsulation_function(LengthOfLength::OneOctet)), TestSpaceDataLinkProtocol::new());
        let mut buffer = [0u8; 16];

        async_sending_end.lower_mut().rejected = true;

        assert_eq!(block_on(async_sending_end.encapsulation_request(&encapsulation_request(&[0xAA, 0xBB], 0b010, None), &mut buffer)).err(), Some(AsyncSendingEndError::DeliverError(TestIoError::Rejected)));
    }

    #[test]
    fn exposes_the_sending_end_and_lower() {
        let mut async_sending_end = AsyncSendingEnd::new(SendingEnd::new(encapsulation_function(LengthOfLength::OneOctet)), TestSpaceDataLinkProtocol::new());

        async_sending_end.sending_end_mut().encapsulation_function = encapsulation_function(LengthOfLength::TwoOctets);
        async_sending_end.lower_mut().rejected = true;

        let mut buffer = [0u8; 16];

        assert_eq!(async_sending_end.sending_end().encapsulation_request(&encapsulation_request(&[0xAA], 0b010, None), &mut buffer).map(|encapsulation_packet| encapsulation_packet.buffer().len()), Ok(5));
        assert!(async_sending_end.lower().rejected);
    }
}
