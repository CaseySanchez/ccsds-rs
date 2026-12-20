use ccsds_io_rs::deliver::Deliver;

pub use crate::service::octet_string_service::octet_string_request::OctetStringRequest;
pub use crate::service::packet_service::packet_request::PacketRequest;
pub use crate::service::sending_end::AsyncSendingEndError;
pub use crate::service::sending_end::sending_end::SendingEnd;

use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;

/// CCSDS 133.0-B-2 - 4.2 Protocol Procedures at the Sending End
pub struct AsyncSendingEnd<'c, Lower> {
    sending_end: SendingEnd<'c>,
    lower: Lower,
}

impl<'c, Lower> AsyncSendingEnd<'c, Lower>
where
    Lower: for<'a> Deliver<&'a [u8]>,
{
    /// CCSDS 133.0-B-2 - 4.2 Protocol Procedures at the Sending End
    pub fn new(sending_end: SendingEnd<'c>, lower: Lower) -> Self {
        Self {
            sending_end,
            lower,
        }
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

    /// CCSDS 133.0-B-2 - 3.4.3.2.4 Effect on Receipt
    pub async fn octet_string_request<'b, OctetString>(&mut self, octet_string_request: &OctetStringRequest<OctetString>, buffer: &'b mut [u8]) -> Result<SpacePacket<'b>, AsyncSendingEndError<Lower::Error>>
    where
        OctetString: AsRef<[u8]>,
    {
        let space_packet = match self.sending_end.octet_string_request(octet_string_request, buffer) {
            Ok(space_packet) => space_packet,
            Err(sending_end_error) => return Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        };

        if let Err(deliver_error) = self.lower.deliver(space_packet.buffer()).await {
            return Err(AsyncSendingEndError::DeliverError(deliver_error));
        }

        Ok(space_packet)
    }

    /// CCSDS 133.0-B-2 - 3.3.3.2.4 Effect on Receipt
    pub async fn packet_request<SpacePacketBuffer, QualityOfServiceRequirement>(&mut self, packet_request: PacketRequest<SpacePacketBuffer, QualityOfServiceRequirement>) -> Result<PacketRequest<SpacePacketBuffer, QualityOfServiceRequirement>, AsyncSendingEndError<Lower::Error>>
    where
        SpacePacketBuffer: AsRef<[u8]>,
    {
        let packet_request = match self.sending_end.packet_request(packet_request) {
            Ok(packet_request) => packet_request,
            Err(sending_end_error) => return Err(AsyncSendingEndError::SendingEndError(sending_end_error)),
        };

        if let Err(deliver_error) = self.lower.deliver(packet_request.space_packet.as_ref()).await {
            return Err(AsyncSendingEndError::DeliverError(deliver_error));
        }

        Ok(packet_request)
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::test_support::RecordingDeliver;
    use ccsds_io_rs::test_support::RecordingDeliverError;
    use ccsds_io_rs::test_support::block_on;

    use crate::function::packet_assembly_function::PacketAssemblyFunctionError;
    use crate::function::packet_transfer_function::PacketTransferFunctionError;
    use crate::service::sending_end::AsyncSendingEndError;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::async_sending_end::AsyncSendingEnd;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service::test::SPACE_PACKET_BUFFER_LENGTH;
    use crate::service::test::octet_string_request;
    use crate::service::test::packet_assembly_functions;
    use crate::service::test::packet_request;
    use crate::service::test::packet_transfer_function;

    type Recording = RecordingDeliver<SPACE_PACKET_BUFFER_LENGTH, 2>;

    #[test]
    fn delivers_assembled_space_packet() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let mut async_sending_end = AsyncSendingEnd::new(sending_end, Recording::new());
        let octet_string = [0xDE, 0xAD];
        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        match block_on(async_sending_end.octet_string_request(&octet_string_request(&octet_string, 0x124), &mut buffer)) {
            Ok(space_packet) => assert_eq!(space_packet.buffer(), &[0x01, 0x24, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD]),
            Err(async_sending_end_error) => panic!("octet string request failed: {:?}", async_sending_end_error),
        }

        assert_eq!(async_sending_end.lower().count(), 1);
        assert_eq!(async_sending_end.lower().data_unit(0), Some(&[0x01, 0x24, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD][..]));
    }

    #[test]
    fn delivers_packet_request_space_packet() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let mut async_sending_end = AsyncSendingEnd::new(sending_end, Recording::new());
        let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        match block_on(async_sending_end.packet_request(packet_request(&space_packet, Some(7)))) {
            Ok(packet_request) => {
                assert_eq!(packet_request.space_packet, &space_packet);
                assert_eq!(packet_request.quality_of_service_requirement, Some(7));
            },
            Err(async_sending_end_error) => panic!("packet request failed: {:?}", async_sending_end_error),
        }

        assert_eq!(async_sending_end.lower().data_unit(0), Some(&space_packet[..]));
    }

    #[test]
    fn returns_sending_end_error_without_delivering() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let mut async_sending_end = AsyncSendingEnd::new(sending_end, Recording::new());
        let octet_string = [0xDE, 0xAD];
        let mut buffer = [0u8; 7];

        assert_eq!(block_on(async_sending_end.octet_string_request(&octet_string_request(&octet_string, 0x124), &mut buffer)).err(), Some(AsyncSendingEndError::SendingEndError(SendingEndError::PacketAssemblyFunctionError(PacketAssemblyFunctionError::BufferTooSmall))));
        assert_eq!(async_sending_end.lower().count(), 0);
    }

    #[test]
    fn returns_packet_request_sending_end_error_without_delivering() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(7));
        let mut async_sending_end = AsyncSendingEnd::new(sending_end, Recording::new());
        let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        assert_eq!(block_on(async_sending_end.packet_request(packet_request(&space_packet, None))).err(), Some(AsyncSendingEndError::SendingEndError(SendingEndError::PacketTransferFunctionError(PacketTransferFunctionError::PacketLengthExceedsMaximum))));
        assert_eq!(async_sending_end.lower().count(), 0);
    }

    #[test]
    fn returns_deliver_error() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let mut async_sending_end = AsyncSendingEnd::new(sending_end, Recording::new());
        let octet_string = [0xDE, 0xAD];
        let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];
        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        async_sending_end.lower_mut().set_rejected(true);

        assert_eq!(block_on(async_sending_end.octet_string_request(&octet_string_request(&octet_string, 0x124), &mut buffer)).err(), Some(AsyncSendingEndError::DeliverError(RecordingDeliverError::Rejected)));
        assert_eq!(block_on(async_sending_end.packet_request(packet_request(&space_packet, None))).err(), Some(AsyncSendingEndError::DeliverError(RecordingDeliverError::Rejected)));
    }

    #[test]
    fn exposes_sending_end() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let mut async_sending_end = AsyncSendingEnd::new(sending_end, Recording::new());
        let octet_string = [0xDE];
        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        if let Err(sending_end_error) = async_sending_end.sending_end_mut().octet_string_request(&octet_string_request(&octet_string, 0x124), &mut buffer) {
            panic!("octet string request failed: {:?}", sending_end_error);
        }

        assert_eq!(async_sending_end.sending_end().packet_assembly_functions[0].packet_sequence_count, 1);
        assert_eq!(async_sending_end.lower().count(), 0);
    }
}
