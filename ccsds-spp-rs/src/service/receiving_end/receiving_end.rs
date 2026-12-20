pub use crate::function::ServiceAccessPoint;
pub use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
pub use crate::function::packet_reception_function::packet_reception_function::PacketReceptionFunction;
pub use crate::service::octet_string_service::octet_string_indication::OctetStringIndication;
pub use crate::service::packet_service::packet_indication::PacketIndication;
pub use crate::service::receiving_end::Indication;
pub use crate::service::receiving_end::ReceivingEndError;

/// CCSDS 133.0-B-2 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'c> {
    pub packet_reception_function: PacketReceptionFunction<'c>,
    pub packet_extraction_functions: &'c mut [PacketExtractionFunction],
}

impl<'c> ReceivingEnd<'c> {
    /// CCSDS 133.0-B-2 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(packet_reception_function: PacketReceptionFunction<'c>, packet_extraction_functions: &'c mut [PacketExtractionFunction]) -> Self {
        Self {
            packet_reception_function,
            packet_extraction_functions,
        }
    }

    /// CCSDS 133.0-B-2 - 4.3 Protocol Procedures at the Receiving End
    pub fn receive<'a>(&mut self, buffer: &'a [u8]) -> Result<Indication<&'a [u8]>, ReceivingEndError> {
        let (service_access_point, space_packet) = match self.packet_reception_function.receive(buffer) {
            Ok(received) => received,
            Err(packet_reception_function_error) => return Err(ReceivingEndError::PacketReceptionFunctionError(packet_reception_function_error)),
        };

        let application_process_identifier = service_access_point.application_process_identifier();

        match service_access_point {
            ServiceAccessPoint::PacketService { .. } => match PacketIndication::new(space_packet.buffer(), application_process_identifier, None) {
                Ok(packet_indication) => Ok(Indication::PacketIndication(packet_indication)),
                Err(packet_service_error) => Err(ReceivingEndError::PacketServiceError(packet_service_error)),
            },
            ServiceAccessPoint::OctetStringService { .. } => {
                let packet_extraction_function = match self.packet_extraction_functions.iter_mut().find(|packet_extraction_function| packet_extraction_function.application_process_identifier == application_process_identifier) {
                    Some(packet_extraction_function) => packet_extraction_function,
                    None => return Err(ReceivingEndError::MissingPacketExtractionFunction(application_process_identifier)),
                };

                match packet_extraction_function.extract(&space_packet) {
                    Ok(octet_string_indication) => Ok(Indication::OctetStringIndication(octet_string_indication)),
                    Err(packet_extraction_function_error) => Err(ReceivingEndError::PacketExtractionFunctionError(packet_extraction_function_error)),
                }
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::packet_reception_function::PacketReceptionFunctionError;
    use crate::function::packet_reception_function::packet_reception_function::PacketReceptionFunction;
    use crate::service::octet_string_service::DataLossIndicator;
    use crate::service::receiving_end::Indication;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::test::SERVICE_ACCESS_POINTS;
    use crate::service::test::packet_extraction_functions;

    #[test]
    fn delivers_packet_indication_to_packet_service_user() {
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        match receiving_end.receive(&buffer) {
            Ok(Indication::PacketIndication(packet_indication)) => {
                assert_eq!(packet_indication.space_packet, &buffer);
                assert_eq!(packet_indication.application_process_identifier, 0x123);
                assert_eq!(packet_indication.packet_loss_indicator, None);
            },
            Ok(Indication::OctetStringIndication(_)) => panic!("unexpected octet string indication"),
            Err(receiving_end_error) => panic!("packet reception failed: {:?}", receiving_end_error),
        }
    }

    #[test]
    fn delivers_octet_string_indication_through_packet_extraction_function() {
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let buffer = [0x01, 0x24, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        match receiving_end.receive(&buffer) {
            Ok(Indication::OctetStringIndication(octet_string_indication)) => {
                assert_eq!(octet_string_indication.octet_string, &[0xDE]);
                assert_eq!(octet_string_indication.application_process_identifier, 0x124);
                assert_eq!(octet_string_indication.data_loss_indicator, Some(DataLossIndicator::NoDataLost));
            },
            Ok(Indication::PacketIndication(_)) => panic!("unexpected packet indication"),
            Err(receiving_end_error) => panic!("packet reception failed: {:?}", receiving_end_error),
        }
    }

    #[test]
    fn rejects_missing_packet_extraction_function() {
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut []);
        let buffer = [0x01, 0x24, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        assert_eq!(receiving_end.receive(&buffer).err(), Some(ReceivingEndError::MissingPacketExtractionFunction(0x124)));
    }

    #[test]
    fn rejects_unmanaged_application_process_identifier() {
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let buffer = [0x01, 0x25, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        assert_eq!(receiving_end.receive(&buffer).err(), Some(ReceivingEndError::PacketReceptionFunctionError(PacketReceptionFunctionError::UnmanagedApplicationProcessIdentifier(0x125))));
    }
}
