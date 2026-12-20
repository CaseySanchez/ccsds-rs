use ccsds_io_rs::receive::Receive;

pub use crate::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;
pub use crate::service::receiving_end::AsyncReceivingEndError;
pub use crate::service::receiving_end::receiving_end::ReceivingEnd;

/// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct AsyncReceivingEnd<'c, SpaceDataLinkProtocolChannel, Lower> {
    receiving_end: ReceivingEnd<'c, SpaceDataLinkProtocolChannel>,
    lower: Lower,
}

impl<'c, SpaceDataLinkProtocolChannel, Lower> AsyncReceivingEnd<'c, SpaceDataLinkProtocolChannel, Lower>
where
    SpaceDataLinkProtocolChannel: PartialEq,
    Lower: for<'r> Receive<Item<'r> = (&'r [u8], SpaceDataLinkProtocolChannel)>,
{
    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(receiving_end: ReceivingEnd<'c, SpaceDataLinkProtocolChannel>, lower: Lower) -> Self {
        Self { receiving_end, lower }
    }

    pub fn receiving_end(&self) -> &ReceivingEnd<'c, SpaceDataLinkProtocolChannel> {
        &self.receiving_end
    }

    pub fn receiving_end_mut(&mut self) -> &mut ReceivingEnd<'c, SpaceDataLinkProtocolChannel> {
        &mut self.receiving_end
    }

    pub fn lower(&self) -> &Lower {
        &self.lower
    }

    pub fn lower_mut(&mut self) -> &mut Lower {
        &mut self.lower
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Option<EncapsulationIndication<&'b [u8], SpaceDataLinkProtocolChannel>>, AsyncReceivingEndError<Lower::Error>> {
        let (encapsulation_packet, space_data_link_protocol_channel) = match self.lower.receive(buffer).await {
            Ok(received) => received,
            Err(receive_error) => return Err(AsyncReceivingEndError::ReceiveError(receive_error)),
        };

        match self.receiving_end.receive(encapsulation_packet, space_data_link_protocol_channel) {
            Ok(encapsulation_indication) => Ok(encapsulation_indication),
            Err(receiving_end_error) => Err(AsyncReceivingEndError::ReceivingEndError(receiving_end_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::test_support::block_on;

    use crate::function::de_encapsulation_function::DeEncapsulationFunctionError;
    use crate::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
    use crate::service::async_test::TestIoError;
    use crate::service::async_test::TestSpaceDataLinkProtocol;
    use crate::service::receiving_end::AsyncReceivingEndError;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::test::SERVICE_ACCESS_POINTS;
    use crate::service::test::SPACE_DATA_LINK_PROTOCOL_CHANNEL;

    fn async_receiving_end() -> AsyncReceivingEnd<'static, u16, TestSpaceDataLinkProtocol> {
        AsyncReceivingEnd::new(ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS)), TestSpaceDataLinkProtocol::new())
    }

    #[test]
    fn returns_encapsulation_indication() {
        let mut async_receiving_end = async_receiving_end();
        let mut buffer = [0u8; 16];

        async_receiving_end.lower_mut().store(&[0b1110_1001, 0x04, 0xDE, 0xAD], SPACE_DATA_LINK_PROTOCOL_CHANNEL);

        match block_on(async_receiving_end.receive(&mut buffer)) {
            Ok(Some(encapsulation_indication)) => {
                assert_eq!(encapsulation_indication.data_unit, &[0xDE, 0xAD]);
                assert_eq!(encapsulation_indication.space_data_link_protocol_channel, SPACE_DATA_LINK_PROTOCOL_CHANNEL);
                assert_eq!(encapsulation_indication.encapsulation_protocol_identifier, 0b010);
                assert_eq!(encapsulation_indication.encapsulation_protocol_identifier_extension, None);
            },
            Ok(None) => panic!("missing encapsulation indication"),
            Err(async_receiving_end_error) => panic!("encapsulation packet reception failed: {:?}", async_receiving_end_error),
        }
    }

    #[test]
    fn discards_idle_packets() {
        let mut async_receiving_end = async_receiving_end();
        let mut buffer = [0u8; 16];

        async_receiving_end.lower_mut().store(&[0b1110_0000], SPACE_DATA_LINK_PROTOCOL_CHANNEL);

        assert!(matches!(block_on(async_receiving_end.receive(&mut buffer)), Ok(None)));
    }

    #[test]
    fn returns_receiving_end_error() {
        let mut async_receiving_end = async_receiving_end();
        let mut buffer = [0u8; 16];

        async_receiving_end.lower_mut().store(&[0b1110_1001, 0x03, 0xAA], 8);

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)).err(), Some(AsyncReceivingEndError::ReceivingEndError(ReceivingEndError::DeEncapsulationFunctionError(DeEncapsulationFunctionError::UnmanagedServiceAccessPoint))));
    }

    #[test]
    fn returns_receive_error() {
        let mut async_receiving_end = async_receiving_end();
        let mut buffer = [0u8; 16];

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)).err(), Some(AsyncReceivingEndError::ReceiveError(TestIoError::Exhausted)));

        async_receiving_end.lower_mut().rejected = true;

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)).err(), Some(AsyncReceivingEndError::ReceiveError(TestIoError::Rejected)));
    }

    #[test]
    fn exposes_the_receiving_end_and_lower() {
        let mut async_receiving_end = async_receiving_end();

        async_receiving_end.receiving_end_mut().de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS[..1]);
        async_receiving_end.lower_mut().rejected = true;

        assert!(matches!(async_receiving_end.receiving_end().receive(&[0b1111_1001, 0x30, 0x03, 0xAA], SPACE_DATA_LINK_PROTOCOL_CHANNEL), Err(ReceivingEndError::DeEncapsulationFunctionError(_))));
        assert!(async_receiving_end.lower().rejected);
    }
}
