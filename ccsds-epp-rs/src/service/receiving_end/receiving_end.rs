pub use crate::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
pub use crate::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;
pub use crate::service::receiving_end::ReceivingEndError;

/// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct ReceivingEnd<'c, SpaceDataLinkProtocolChannel> {
    pub de_encapsulation_function: DeEncapsulationFunction<'c, SpaceDataLinkProtocolChannel>,
}

impl<'c, SpaceDataLinkProtocolChannel: PartialEq> ReceivingEnd<'c, SpaceDataLinkProtocolChannel> {
    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(de_encapsulation_function: DeEncapsulationFunction<'c, SpaceDataLinkProtocolChannel>) -> Self {
        Self { de_encapsulation_function }
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn receive<'a>(&self, buffer: &'a [u8], space_data_link_protocol_channel: SpaceDataLinkProtocolChannel) -> Result<Option<EncapsulationIndication<&'a [u8], SpaceDataLinkProtocolChannel>>, ReceivingEndError> {
        match self.de_encapsulation_function.de_encapsulate(buffer, space_data_link_protocol_channel) {
            Ok(encapsulation_indication) => Ok(encapsulation_indication),
            Err(de_encapsulation_function_error) => Err(ReceivingEndError::DeEncapsulationFunctionError(de_encapsulation_function_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::de_encapsulation_function::DeEncapsulationFunctionError;
    use crate::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
    use crate::service::receiving_end::ReceivingEndError;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::test::SERVICE_ACCESS_POINTS;
    use crate::service::test::SPACE_DATA_LINK_PROTOCOL_CHANNEL;

    #[test]
    fn delivers_encapsulation_indication() {
        let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS));

        match receiving_end.receive(&[0b1110_1001, 0x04, 0xDE, 0xAD], SPACE_DATA_LINK_PROTOCOL_CHANNEL) {
            Ok(Some(encapsulation_indication)) => {
                assert_eq!(encapsulation_indication.data_unit, &[0xDE, 0xAD]);
                assert_eq!(encapsulation_indication.space_data_link_protocol_channel, SPACE_DATA_LINK_PROTOCOL_CHANNEL);
                assert_eq!(encapsulation_indication.encapsulation_protocol_identifier, 0b010);
                assert_eq!(encapsulation_indication.encapsulation_protocol_identifier_extension, None);
            },
            Ok(None) => panic!("missing encapsulation indication"),
            Err(receiving_end_error) => panic!("encapsulation packet reception failed: {:?}", receiving_end_error),
        }
    }

    #[test]
    fn discards_idle_packets() {
        let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS));

        assert!(matches!(receiving_end.receive(&[0b1110_0000], SPACE_DATA_LINK_PROTOCOL_CHANNEL), Ok(None)));
    }

    #[test]
    fn returns_de_encapsulation_function_error() {
        let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS));

        assert_eq!(receiving_end.receive(&[0b1110_1001, 0x03, 0xAA], 8).err(), Some(ReceivingEndError::DeEncapsulationFunctionError(DeEncapsulationFunctionError::UnmanagedServiceAccessPoint)));
    }
}
