use ccsds_io_rs::receive::Receive;
use ccsds_io_rs::receive::ReceivedOctets;

pub use crate::service::receiving_end::AsyncReceivingEndError;
pub use crate::service::receiving_end::Indication;
pub use crate::service::receiving_end::receiving_end::ReceivingEnd;

/// CCSDS 133.0-B-2 - 4.3 Protocol Procedures at the Receiving End
pub struct AsyncReceivingEnd<'c, Lower> {
    receiving_end: ReceivingEnd<'c>,
    lower: Lower,
}

impl<'c, Lower> AsyncReceivingEnd<'c, Lower>
where
    Lower: Receive,
    for<'r> Lower::Item<'r>: ReceivedOctets<'r>,
{
    /// CCSDS 133.0-B-2 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(receiving_end: ReceivingEnd<'c>, lower: Lower) -> Self {
        Self {
            receiving_end,
            lower,
        }
    }

    pub fn receiving_end(&self) -> &ReceivingEnd<'c> {
        &self.receiving_end
    }

    pub fn receiving_end_mut(&mut self) -> &mut ReceivingEnd<'c> {
        &mut self.receiving_end
    }

    pub fn lower(&self) -> &Lower {
        &self.lower
    }

    pub fn lower_mut(&mut self) -> &mut Lower {
        &mut self.lower
    }

    /// CCSDS 133.0-B-2 - 4.3 Protocol Procedures at the Receiving End
    pub async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Indication<&'b [u8]>, AsyncReceivingEndError<Lower::Error>> {
        let space_packet = match self.lower.receive(buffer).await {
            Ok(space_packet) => space_packet.into_octets(),
            Err(receive_error) => return Err(AsyncReceivingEndError::ReceiveError(receive_error)),
        };

        match self.receiving_end.receive(space_packet) {
            Ok(indication) => Ok(indication),
            Err(receiving_end_error) => Err(AsyncReceivingEndError::ReceivingEndError(receiving_end_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::test_support::ReplayReceive;
    use ccsds_io_rs::test_support::ReplayReceiveError;
    use ccsds_io_rs::test_support::block_on;

    use crate::function::packet_reception_function::PacketReceptionFunctionError;
    use crate::function::packet_reception_function::packet_reception_function::PacketReceptionFunction;
    use crate::service::octet_string_service::DataLossIndicator;
    use crate::service::receiving_end::AsyncReceivingEndError;
    use crate::service::receiving_end::Indication;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::test::SERVICE_ACCESS_POINTS;
    use crate::service::test::SPACE_PACKET_BUFFER_LENGTH;
    use crate::service::test::packet_extraction_functions;

    #[test]
    fn returns_packet_indication() {
        let mut packet_extraction_functions = packet_extraction_functions();
        let receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let data_units: [&[u8]; 1] = [&[0x01, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE]];
        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, ReplayReceive::new(&data_units));
        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        match block_on(async_receiving_end.receive(&mut buffer)) {
            Ok(Indication::PacketIndication(packet_indication)) => {
                assert_eq!(packet_indication.space_packet, data_units[0]);
                assert_eq!(packet_indication.application_process_identifier, 0x123);
                assert_eq!(packet_indication.packet_loss_indicator, None);
            },
            Ok(Indication::OctetStringIndication(_)) => panic!("unexpected octet string indication"),
            Err(async_receiving_end_error) => panic!("packet reception failed: {:?}", async_receiving_end_error),
        }
    }

    #[test]
    fn returns_octet_string_indication() {
        let mut packet_extraction_functions = packet_extraction_functions();
        let receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let data_units: [&[u8]; 1] = [&[0x01, 0x24, 0xC0, 0x00, 0x00, 0x00, 0xDE]];
        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, ReplayReceive::new(&data_units));
        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        match block_on(async_receiving_end.receive(&mut buffer)) {
            Ok(Indication::OctetStringIndication(octet_string_indication)) => {
                assert_eq!(octet_string_indication.octet_string, &[0xDE]);
                assert_eq!(octet_string_indication.application_process_identifier, 0x124);
                assert_eq!(octet_string_indication.data_loss_indicator, Some(DataLossIndicator::NoDataLost));
            },
            Ok(Indication::PacketIndication(_)) => panic!("unexpected packet indication"),
            Err(async_receiving_end_error) => panic!("packet reception failed: {:?}", async_receiving_end_error),
        }
    }

    #[test]
    fn returns_receiving_end_error() {
        let mut packet_extraction_functions = packet_extraction_functions();
        let receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let data_units: [&[u8]; 1] = [&[0x01, 0x25, 0xC0, 0x00, 0x00, 0x00, 0xDE]];
        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, ReplayReceive::new(&data_units));
        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)).err(), Some(AsyncReceivingEndError::ReceivingEndError(ReceivingEndError::PacketReceptionFunctionError(PacketReceptionFunctionError::UnmanagedApplicationProcessIdentifier(0x125)))));
    }

    #[test]
    fn returns_receive_error() {
        let mut packet_extraction_functions = packet_extraction_functions();
        let receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let data_units: [&[u8]; 1] = [&[0x01, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE]];
        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, ReplayReceive::new(&data_units));
        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        async_receiving_end.lower_mut().set_rejected(true);

        assert_eq!(block_on(async_receiving_end.receive(&mut buffer)).err(), Some(AsyncReceivingEndError::ReceiveError(ReplayReceiveError::Rejected)));
        assert_eq!(async_receiving_end.lower().remaining(), 1);
    }

    #[test]
    fn exposes_receiving_end() {
        let mut packet_extraction_functions = packet_extraction_functions();
        let receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let data_units: [&[u8]; 0] = [];
        let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, ReplayReceive::new(&data_units));
        let space_packet = [0x01, 0x24, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        if let Err(receiving_end_error) = async_receiving_end.receiving_end_mut().receive(&space_packet) {
            panic!("packet reception failed: {:?}", receiving_end_error);
        }

        assert_eq!(async_receiving_end.receiving_end().packet_extraction_functions[0].expected_packet_sequence_count, Some(1));
    }
}
