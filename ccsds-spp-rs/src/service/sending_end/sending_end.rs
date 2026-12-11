pub use crate::function::packet_assembly_function::packet_assembly_function::PacketAssemblyFunction;
pub use crate::function::packet_transfer_function::packet_transfer_function::PacketTransferFunction;
pub use crate::service::octet_string_service::octet_string_request::OctetStringRequest;
pub use crate::service::packet_service::packet_request::PacketRequest;
pub use crate::service::sending_end::SendingEndError;

use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;

/// CCSDS 133.0-B-2 - 4.2 Protocol Procedures at the Sending End
pub struct SendingEnd<'c, Sender> {
    pub packet_assembly_functions: &'c mut [PacketAssemblyFunction],
    pub packet_transfer_function: PacketTransferFunction,
    pub sender: Sender,
    pub buffer: &'c mut [u8],
}

impl<'c, Sender> SendingEnd<'c, Sender> {
    /// CCSDS 133.0-B-2 - 4.2 Protocol Procedures at the Sending End
    pub fn new(packet_assembly_functions: &'c mut [PacketAssemblyFunction], packet_transfer_function: PacketTransferFunction, sender: Sender, buffer: &'c mut [u8]) -> Self {
        Self {
            packet_assembly_functions,
            packet_transfer_function,
            sender,
            buffer,
        }
    }

    /// CCSDS 133.0-B-2 - 4.2.2 Packet Assembly Function
    fn assemble<'b, SenderError>(packet_assembly_functions: &mut [PacketAssemblyFunction], buffer: &'b mut [u8], octet_string_request: &OctetStringRequest<'_>) -> Result<SpacePacket<'b>, SendingEndError<SenderError>> {
        let application_process_identifier = octet_string_request.application_process_identifier;

        let packet_assembly_function = match packet_assembly_functions.iter_mut().find(|packet_assembly_function| packet_assembly_function.application_process_identifier == application_process_identifier) {
            Some(packet_assembly_function) => packet_assembly_function,
            None => return Err(SendingEndError::UnmanagedApplicationProcessIdentifier(application_process_identifier)),
        };

        match packet_assembly_function.assemble(octet_string_request, buffer) {
            Ok(space_packet) => Ok(space_packet),
            Err(packet_assembly_function_error) => Err(SendingEndError::PacketAssemblyFunctionError(packet_assembly_function_error)),
        }
    }
}

impl<'c, 'r, Sender, SenderError> SyncSender<OctetStringRequest<'r>> for SendingEnd<'c, Sender>
where
    Sender: for<'p> SyncSender<SpacePacket<'p>, Error = SenderError>,
{
    type Error = SendingEndError<SenderError>;

    /// CCSDS 133.0-B-2 - 3.4.3.2.4 Effect on Receipt
    fn send(&mut self, octet_string_request: &OctetStringRequest<'r>) -> Result<(), Self::Error> {
        let space_packet = match Self::assemble(&mut *self.packet_assembly_functions, &mut *self.buffer, octet_string_request) {
            Ok(space_packet) => space_packet,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let space_packet = match self.packet_transfer_function.transfer(&space_packet) {
            Ok(space_packet) => space_packet,
            Err(packet_transfer_function_error) => return Err(SendingEndError::PacketTransferFunctionError(packet_transfer_function_error)),
        };

        match self.sender.send(space_packet) {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(SendingEndError::SenderError(sender_error)),
        }
    }
}

impl<'c, 'r, Sender, SenderError> AsyncSender<OctetStringRequest<'r>> for SendingEnd<'c, Sender>
where
    Sender: for<'p> AsyncSender<SpacePacket<'p>, Error = SenderError>,
{
    type Error = SendingEndError<SenderError>;

    /// CCSDS 133.0-B-2 - 3.4.3.2.4 Effect on Receipt
    async fn send(&mut self, octet_string_request: &OctetStringRequest<'r>) -> Result<(), Self::Error> {
        let space_packet = match Self::assemble(&mut *self.packet_assembly_functions, &mut *self.buffer, octet_string_request) {
            Ok(space_packet) => space_packet,
            Err(sending_end_error) => return Err(sending_end_error),
        };

        let space_packet = match self.packet_transfer_function.transfer(&space_packet) {
            Ok(space_packet) => space_packet,
            Err(packet_transfer_function_error) => return Err(SendingEndError::PacketTransferFunctionError(packet_transfer_function_error)),
        };

        match self.sender.send(space_packet).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(SendingEndError::SenderError(sender_error)),
        }
    }
}

impl<'c, 'r, Sender, QualityOfServiceRequirement> SyncSender<PacketRequest<'r, QualityOfServiceRequirement>> for SendingEnd<'c, Sender>
where
    Sender: SyncSender<PacketRequest<'r, QualityOfServiceRequirement>>,
{
    type Error = SendingEndError<<Sender as SyncSender<PacketRequest<'r, QualityOfServiceRequirement>>>::Error>;

    /// CCSDS 133.0-B-2 - 3.3.3.2.4 Effect on Receipt
    fn send(&mut self, packet_request: &PacketRequest<'r, QualityOfServiceRequirement>) -> Result<(), Self::Error> {
        if let Err(packet_transfer_function_error) = self.packet_transfer_function.transfer(&packet_request.space_packet) {
            return Err(SendingEndError::PacketTransferFunctionError(packet_transfer_function_error));
        }

        match self.sender.send(packet_request) {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(SendingEndError::SenderError(sender_error)),
        }
    }
}

impl<'c, 'r, Sender, QualityOfServiceRequirement> AsyncSender<PacketRequest<'r, QualityOfServiceRequirement>> for SendingEnd<'c, Sender>
where
    Sender: AsyncSender<PacketRequest<'r, QualityOfServiceRequirement>>,
{
    type Error = SendingEndError<<Sender as AsyncSender<PacketRequest<'r, QualityOfServiceRequirement>>>::Error>;

    /// CCSDS 133.0-B-2 - 3.3.3.2.4 Effect on Receipt
    async fn send(&mut self, packet_request: &PacketRequest<'r, QualityOfServiceRequirement>) -> Result<(), Self::Error> {
        if let Err(packet_transfer_function_error) = self.packet_transfer_function.transfer(&packet_request.space_packet) {
            return Err(SendingEndError::PacketTransferFunctionError(packet_transfer_function_error));
        }

        match self.sender.send(packet_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(SendingEndError::SenderError(sender_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::packet_transfer_function::PacketTransferFunctionError;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service::test::LOOPBACK_LENGTH;
    use crate::service::test::Loopback;
    use crate::service::test::block_on;
    use crate::service::test::octet_string_request;
    use crate::service::test::packet_assembly_functions;
    use crate::service::test::packet_request;
    use crate::service::test::packet_transfer_function;

    #[test]
    fn assembles_and_transfers_octet_string() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut buffer = [0u8; LOOPBACK_LENGTH];
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(LOOPBACK_LENGTH), Loopback::new(), &mut buffer);
        let octet_string = [0xDE, 0xAD];

        if let Err(sending_end_error) = SyncSender::send(&mut sending_end, &octet_string_request(&octet_string, 0x124)) {
            panic!("octet string request failed: {:?}", sending_end_error);
        }

        assert_eq!(&sending_end.sender.buffer[..sending_end.sender.length], &[0x01, 0x24, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD]);

        if let Err(sending_end_error) = block_on(AsyncSender::send(&mut sending_end, &octet_string_request(&octet_string, 0x124))) {
            panic!("octet string request failed: {:?}", sending_end_error);
        }

        assert_eq!(&sending_end.sender.buffer[..sending_end.sender.length], &[0x01, 0x24, 0xC0, 0x01, 0x00, 0x01, 0xDE, 0xAD]);
    }

    #[test]
    fn transfers_packet_request_with_quality_of_service_requirement() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut buffer = [0u8; LOOPBACK_LENGTH];
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(LOOPBACK_LENGTH), Loopback::new(), &mut buffer);
        let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        if let Err(sending_end_error) = SyncSender::send(&mut sending_end, &packet_request(&space_packet, Some(7))) {
            panic!("packet request failed: {:?}", sending_end_error);
        }

        assert_eq!(&sending_end.sender.buffer[..sending_end.sender.length], &space_packet);
        assert_eq!(sending_end.sender.quality_of_service_requirement, Some(7));
    }

    #[test]
    fn rejects_unmanaged_application_process_identifier() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut buffer = [0u8; LOOPBACK_LENGTH];
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(LOOPBACK_LENGTH), Loopback::new(), &mut buffer);
        let octet_string = [0xDE];

        assert_eq!(SyncSender::send(&mut sending_end, &octet_string_request(&octet_string, 0x125)), Err(SendingEndError::UnmanagedApplicationProcessIdentifier(0x125)));
    }

    #[test]
    fn rejects_packet_length_exceeding_maximum() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut buffer = [0u8; LOOPBACK_LENGTH];
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(7), Loopback::new(), &mut buffer);
        let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        assert_eq!(SyncSender::send(&mut sending_end, &packet_request(&space_packet, None)), Err(SendingEndError::PacketTransferFunctionError(PacketTransferFunctionError::PacketLengthExceedsMaximum)));
        assert_eq!(sending_end.sender.length, 0);
    }
}
