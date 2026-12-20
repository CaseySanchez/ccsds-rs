pub use crate::function::packet_assembly_function::packet_assembly_function::PacketAssemblyFunction;
pub use crate::function::packet_transfer_function::packet_transfer_function::PacketTransferFunction;
pub use crate::service::octet_string_service::octet_string_request::OctetStringRequest;
pub use crate::service::packet_service::packet_request::PacketRequest;
pub use crate::service::sending_end::SendingEndError;

use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;

/// CCSDS 133.0-B-2 - 4.2 Protocol Procedures at the Sending End
pub struct SendingEnd<'c> {
    pub packet_assembly_functions: &'c mut [PacketAssemblyFunction],
    pub packet_transfer_function: PacketTransferFunction,
}

impl<'c> SendingEnd<'c> {
    /// CCSDS 133.0-B-2 - 4.2 Protocol Procedures at the Sending End
    pub fn new(packet_assembly_functions: &'c mut [PacketAssemblyFunction], packet_transfer_function: PacketTransferFunction) -> Self {
        Self {
            packet_assembly_functions,
            packet_transfer_function,
        }
    }

    /// CCSDS 133.0-B-2 - 3.4.3.2.4 Effect on Receipt
    pub fn octet_string_request<'b, OctetString>(&mut self, octet_string_request: &OctetStringRequest<OctetString>, buffer: &'b mut [u8]) -> Result<SpacePacket<'b>, SendingEndError>
    where
        OctetString: AsRef<[u8]>,
    {
        let application_process_identifier = octet_string_request.application_process_identifier;

        let packet_assembly_function = match self.packet_assembly_functions.iter_mut().find(|packet_assembly_function| packet_assembly_function.application_process_identifier == application_process_identifier) {
            Some(packet_assembly_function) => packet_assembly_function,
            None => return Err(SendingEndError::UnmanagedApplicationProcessIdentifier(application_process_identifier)),
        };

        let space_packet = match packet_assembly_function.assemble(octet_string_request, buffer) {
            Ok(space_packet) => space_packet,
            Err(packet_assembly_function_error) => return Err(SendingEndError::PacketAssemblyFunctionError(packet_assembly_function_error)),
        };

        if let Err(packet_transfer_function_error) = self.packet_transfer_function.transfer(&space_packet) {
            return Err(SendingEndError::PacketTransferFunctionError(packet_transfer_function_error));
        }

        Ok(space_packet)
    }

    /// CCSDS 133.0-B-2 - 3.3.3.2.4 Effect on Receipt
    pub fn packet_request<SpacePacketBuffer, QualityOfServiceRequirement>(&mut self, packet_request: PacketRequest<SpacePacketBuffer, QualityOfServiceRequirement>) -> Result<PacketRequest<SpacePacketBuffer, QualityOfServiceRequirement>, SendingEndError>
    where
        SpacePacketBuffer: AsRef<[u8]>,
    {
        let space_packet = match SpacePacket::new(packet_request.space_packet.as_ref()) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => return Err(SendingEndError::SpacePacketError(space_packet_error)),
        };

        if let Err(packet_transfer_function_error) = self.packet_transfer_function.transfer(&space_packet) {
            return Err(SendingEndError::PacketTransferFunctionError(packet_transfer_function_error));
        }

        Ok(packet_request)
    }
}

#[cfg(test)]
mod test {
    use crate::function::packet_assembly_function::PacketAssemblyFunctionError;
    use crate::function::packet_transfer_function::PacketTransferFunctionError;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service::test::SPACE_PACKET_BUFFER_LENGTH;
    use crate::service::test::octet_string_request;
    use crate::service::test::packet_assembly_functions;
    use crate::service::test::packet_request;
    use crate::service::test::packet_transfer_function;

    #[test]
    fn assembles_and_transfers_octet_string() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let octet_string = [0xDE, 0xAD];
        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        match sending_end.octet_string_request(&octet_string_request(&octet_string, 0x124), &mut buffer) {
            Ok(space_packet) => assert_eq!(space_packet.buffer(), &[0x01, 0x24, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD]),
            Err(sending_end_error) => panic!("octet string request failed: {:?}", sending_end_error),
        }

        match sending_end.octet_string_request(&octet_string_request(&octet_string, 0x124), &mut buffer) {
            Ok(space_packet) => assert_eq!(space_packet.buffer(), &[0x01, 0x24, 0xC0, 0x01, 0x00, 0x01, 0xDE, 0xAD]),
            Err(sending_end_error) => panic!("octet string request failed: {:?}", sending_end_error),
        }
    }

    #[test]
    fn transfers_packet_request_with_quality_of_service_requirement() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        match sending_end.packet_request(packet_request(&space_packet, Some(7))) {
            Ok(packet_request) => {
                assert_eq!(packet_request.space_packet, &space_packet);
                assert_eq!(packet_request.quality_of_service_requirement, Some(7));
            },
            Err(sending_end_error) => panic!("packet request failed: {:?}", sending_end_error),
        }
    }

    #[test]
    fn rejects_unmanaged_application_process_identifier() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let octet_string = [0xDE];
        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        assert_eq!(sending_end.octet_string_request(&octet_string_request(&octet_string, 0x125), &mut buffer).err(), Some(SendingEndError::UnmanagedApplicationProcessIdentifier(0x125)));
    }

    #[test]
    fn rejects_buffer_too_small() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let octet_string = [0xDE, 0xAD];
        let mut buffer = [0u8; 7];

        assert_eq!(sending_end.octet_string_request(&octet_string_request(&octet_string, 0x124), &mut buffer).err(), Some(SendingEndError::PacketAssemblyFunctionError(PacketAssemblyFunctionError::BufferTooSmall)));
    }

    #[test]
    fn rejects_assembled_packet_length_exceeding_maximum() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(7));
        let octet_string = [0xDE, 0xAD];
        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        assert_eq!(sending_end.octet_string_request(&octet_string_request(&octet_string, 0x124), &mut buffer).err(), Some(SendingEndError::PacketTransferFunctionError(PacketTransferFunctionError::PacketLengthExceedsMaximum)));
    }

    #[test]
    fn rejects_packet_length_exceeding_maximum() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(7));
        let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        assert_eq!(sending_end.packet_request(packet_request(&space_packet, None)).err(), Some(SendingEndError::PacketTransferFunctionError(PacketTransferFunctionError::PacketLengthExceedsMaximum)));
    }
}
