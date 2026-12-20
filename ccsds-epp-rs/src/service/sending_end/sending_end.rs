pub use crate::function::encapsulation_function::encapsulation_function::EncapsulationFunction;
pub use crate::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
pub use crate::service::sending_end::SendingEndError;

use crate::protocol_data_unit::encapsulation_packet::encapsulation_packet::EncapsulationPacket;

/// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
pub struct SendingEnd<'c> {
    pub encapsulation_function: EncapsulationFunction<'c>,
}

impl<'c> SendingEnd<'c> {
    /// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
    pub fn new(encapsulation_function: EncapsulationFunction<'c>) -> Self {
        Self { encapsulation_function }
    }

    /// CCSDS 133.1-B-3 - 3.3.2.4 Effect on Receipt
    pub fn encapsulation_request<'b, DataUnitBuffer, SpaceDataLinkProtocolChannel>(&self, encapsulation_request: &EncapsulationRequest<DataUnitBuffer, SpaceDataLinkProtocolChannel>, buffer: &'b mut [u8]) -> Result<EncapsulationPacket<'b>, SendingEndError>
    where
        DataUnitBuffer: AsRef<[u8]>,
    {
        match self.encapsulation_function.encapsulate(encapsulation_request, buffer) {
            Ok(encapsulation_packet) => Ok(encapsulation_packet),
            Err(encapsulation_function_error) => Err(SendingEndError::EncapsulationFunctionError(encapsulation_function_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::encapsulation_function::EncapsulationFunctionError;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
    use crate::service::sending_end::SendingEndError;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service::test::encapsulation_function;
    use crate::service::test::encapsulation_request;

    #[test]
    fn encapsulates_data_unit() {
        let sending_end = SendingEnd::new(encapsulation_function(LengthOfLength::OneOctet));
        let mut buffer = [0u8; 16];

        match sending_end.encapsulation_request(&encapsulation_request(&[0xAA, 0xBB], 0b010, None), &mut buffer) {
            Ok(encapsulation_packet) => assert_eq!(encapsulation_packet.buffer(), &[0b1110_1001, 0x04, 0xAA, 0xBB]),
            Err(sending_end_error) => panic!("encapsulation request failed: {:?}", sending_end_error),
        }
    }

    #[test]
    fn returns_encapsulation_function_error() {
        let sending_end = SendingEnd::new(encapsulation_function(LengthOfLength::OneOctet));
        let mut buffer = [0u8; 64];

        assert_eq!(sending_end.encapsulation_request(&encapsulation_request(&[0u8; 33], 0b010, None), &mut buffer).err(), Some(SendingEndError::EncapsulationFunctionError(EncapsulationFunctionError::InvalidDataUnitLength)));
    }
}
