pub use crate::function::encapsulation_function::EncapsulationFunctionError;
pub use crate::protocol_data_unit::encapsulation_packet::encapsulation_packet::EncapsulationPacket;
pub use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
pub use crate::service::encapsulation_service::encapsulation_request::EncapsulationRequest;

use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_MAXIMUM;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::encapsulation_packet::packet_header::PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET;
use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;
use crate::protocol_data_unit::encapsulation_packet::packet_header::packet_header_mut::PacketHeaderMut;
use crate::service_data_unit::data_unit::DATA_UNIT_MAXIMUM_LENGTH;

/// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
pub struct EncapsulationFunction<'c> {
    pub length_of_length: LengthOfLength,
    pub minimum_data_unit_length: u64,
    pub maximum_data_unit_length: u64,
    pub valid_encapsulation_protocol_identifiers: &'c [u8],
    pub valid_extended_encapsulation_protocol_identifiers: &'c [u8],
}

impl<'c> EncapsulationFunction<'c> {
    /// CCSDS 133.1-B-3 - 5 Managed Parameters
    pub fn new(length_of_length: LengthOfLength, minimum_data_unit_length: u64, maximum_data_unit_length: u64, valid_encapsulation_protocol_identifiers: &'c [u8], valid_extended_encapsulation_protocol_identifiers: &'c [u8]) -> Result<Self, EncapsulationFunctionError> {
        if minimum_data_unit_length > DATA_UNIT_MAXIMUM_LENGTH {
            return Err(EncapsulationFunctionError::InvalidMinimumDataUnitLength);
        }

        if maximum_data_unit_length > DATA_UNIT_MAXIMUM_LENGTH {
            return Err(EncapsulationFunctionError::InvalidMaximumDataUnitLength);
        }

        if valid_encapsulation_protocol_identifiers.iter().any(|encapsulation_protocol_identifier| *encapsulation_protocol_identifier > ENCAPSULATION_PROTOCOL_IDENTIFIER_MAXIMUM) {
            return Err(EncapsulationFunctionError::InvalidValidEncapsulationProtocolIdentifiers);
        }

        if valid_extended_encapsulation_protocol_identifiers.iter().any(|extended_encapsulation_protocol_identifier| *extended_encapsulation_protocol_identifier > ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_MAXIMUM) {
            return Err(EncapsulationFunctionError::InvalidValidExtendedEncapsulationProtocolIdentifiers);
        }

        Ok(Self {
            length_of_length,
            minimum_data_unit_length,
            maximum_data_unit_length,
            valid_encapsulation_protocol_identifiers,
            valid_extended_encapsulation_protocol_identifiers,
        })
    }

    /// CCSDS 133.1-B-3 - 4.2 Procedures at the Sending End
    pub fn encapsulate<'b, SpaceDataLinkProtocolChannel>(&self, encapsulation_request: &EncapsulationRequest<'_, SpaceDataLinkProtocolChannel>, buffer: &'b mut [u8]) -> Result<EncapsulationPacket<'b>, EncapsulationFunctionError> {
        let data_unit = encapsulation_request.data_unit.buffer;

        if !(self.minimum_data_unit_length..=self.maximum_data_unit_length).contains(&(data_unit.len() as u64)) {
            return Err(EncapsulationFunctionError::InvalidDataUnitLength);
        }

        if !self.valid_encapsulation_protocol_identifiers.contains(&encapsulation_request.encapsulation_protocol_identifier) {
            return Err(EncapsulationFunctionError::InvalidEncapsulationProtocolIdentifier);
        }

        if let Some(encapsulation_protocol_identifier_extension) = encapsulation_request.encapsulation_protocol_identifier_extension
            && !self.valid_extended_encapsulation_protocol_identifiers.contains(&encapsulation_protocol_identifier_extension)
        {
            return Err(EncapsulationFunctionError::InvalidEncapsulationProtocolIdentifierExtension);
        }

        let packet_header_start = 0usize;
        let packet_header_end = packet_header_start + self.length_of_length.packet_header_length();

        let encapsulated_data_field_start = packet_header_end;
        let encapsulated_data_field_end = encapsulated_data_field_start + data_unit.len();

        if encapsulated_data_field_end as u64 > u64::from(self.length_of_length.packet_length_maximum()) {
            return Err(EncapsulationFunctionError::PacketLengthExceedsMaximum);
        }

        if encapsulated_data_field_end > buffer.len() {
            return Err(EncapsulationFunctionError::BufferTooSmall);
        }

        if let Err(packet_header_error) = self.write_packet_header(encapsulation_request, &mut buffer[packet_header_start..packet_header_end], encapsulated_data_field_end as u32) {
            return Err(EncapsulationFunctionError::PacketHeaderError(packet_header_error));
        }

        buffer[encapsulated_data_field_start..encapsulated_data_field_end].copy_from_slice(data_unit);

        let buffer: &'b [u8] = buffer;

        let encapsulation_packet = match EncapsulationPacket::new(&buffer[packet_header_start..encapsulated_data_field_end]) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(encapsulation_packet_error) => return Err(EncapsulationFunctionError::EncapsulationPacketError(encapsulation_packet_error)),
        };

        if let Err(encapsulation_packet_error) = encapsulation_packet.validate() {
            return Err(EncapsulationFunctionError::EncapsulationPacketError(encapsulation_packet_error));
        }

        Ok(encapsulation_packet)
    }

    /// CCSDS 133.1-B-3 - 4.1.2 Encapsulation Packet Header
    fn write_packet_header<SpaceDataLinkProtocolChannel>(&self, encapsulation_request: &EncapsulationRequest<'_, SpaceDataLinkProtocolChannel>, buffer: &mut [u8], packet_length: u32) -> Result<(), PacketHeaderError> {
        let mut packet_header = match PacketHeaderMut::new(buffer) {
            Ok(packet_header) => packet_header,
            Err(packet_header_error) => return Err(packet_header_error),
        };

        if let Err(packet_header_error) = packet_header.set_packet_version_number(PACKET_VERSION_NUMBER_ENCAPSULATION_PACKET) {
            return Err(packet_header_error);
        }

        if let Err(packet_header_error) = packet_header.set_encapsulation_protocol_identifier(encapsulation_request.encapsulation_protocol_identifier) {
            return Err(packet_header_error);
        }

        if let Err(packet_header_error) = packet_header.set_length_of_length(self.length_of_length) {
            return Err(packet_header_error);
        }

        if self.length_of_length.user_defined_field_present() || encapsulation_request.user_defined_field.is_some() {
            let user_defined_field = encapsulation_request.user_defined_field.unwrap_or(0);

            if let Err(packet_header_error) = packet_header.set_user_defined_field(user_defined_field) {
                return Err(packet_header_error);
            }
        }

        if self.length_of_length.user_defined_field_present() || encapsulation_request.encapsulation_protocol_identifier_extension.is_some() {
            let encapsulation_protocol_identifier_extension = encapsulation_request.encapsulation_protocol_identifier_extension.unwrap_or(0);

            if let Err(packet_header_error) = packet_header.set_encapsulation_protocol_identifier_extension(encapsulation_protocol_identifier_extension) {
                return Err(packet_header_error);
            }
        }

        if self.length_of_length.ccsds_defined_field_present()
            && let Err(packet_header_error) = packet_header.set_ccsds_defined_field(0)
        {
            return Err(packet_header_error);
        }

        if self.length_of_length != LengthOfLength::Absent
            && let Err(packet_header_error) = packet_header.set_packet_length(packet_length)
        {
            return Err(packet_header_error);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::function::encapsulation_function::EncapsulationFunctionError;
    use crate::function::encapsulation_function::encapsulation_function::EncapsulationFunction;
    use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::PacketHeaderError;
    use crate::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
    use crate::service_data_unit::data_unit::data_unit::DataUnit;

    const VALID_ENCAPSULATION_PROTOCOL_IDENTIFIERS: [u8; 4] = [0b000, 0b010, 0b110, 0b111];
    const VALID_EXTENDED_ENCAPSULATION_PROTOCOL_IDENTIFIERS: [u8; 1] = [0b0011];

    fn encapsulation_function(length_of_length: LengthOfLength) -> EncapsulationFunction<'static> {
        match EncapsulationFunction::new(length_of_length, 0, 16, &VALID_ENCAPSULATION_PROTOCOL_IDENTIFIERS, &VALID_EXTENDED_ENCAPSULATION_PROTOCOL_IDENTIFIERS) {
            Ok(encapsulation_function) => encapsulation_function,
            Err(encapsulation_function_error) => panic!("invalid encapsulation function: {:?}", encapsulation_function_error),
        }
    }

    fn encapsulation_request(buffer: &[u8], encapsulation_protocol_identifier: u8, encapsulation_protocol_identifier_extension: Option<u8>, user_defined_field: Option<u8>) -> EncapsulationRequest<'_, u16> {
        let data_unit = match DataUnit::new(buffer) {
            Ok(data_unit) => data_unit,
            Err(data_unit_error) => panic!("invalid data unit: {:?}", data_unit_error),
        };

        match EncapsulationRequest::new(data_unit, 0u16, encapsulation_protocol_identifier, encapsulation_protocol_identifier_extension, user_defined_field) {
            Ok(encapsulation_request) => encapsulation_request,
            Err(encapsulation_service_error) => panic!("invalid encapsulation request: {:?}", encapsulation_service_error),
        }
    }

    #[test]
    fn rejects_invalid_managed_parameters() {
        assert_eq!(EncapsulationFunction::new(LengthOfLength::OneOctet, 4_294_967_288, 0, &[], &[]).err(), Some(EncapsulationFunctionError::InvalidMinimumDataUnitLength));
        assert_eq!(EncapsulationFunction::new(LengthOfLength::OneOctet, 0, 4_294_967_288, &[], &[]).err(), Some(EncapsulationFunctionError::InvalidMaximumDataUnitLength));
        assert_eq!(EncapsulationFunction::new(LengthOfLength::OneOctet, 0, 0, &[0b1000], &[]).err(), Some(EncapsulationFunctionError::InvalidValidEncapsulationProtocolIdentifiers));
        assert_eq!(EncapsulationFunction::new(LengthOfLength::OneOctet, 0, 0, &[], &[0b10000]).err(), Some(EncapsulationFunctionError::InvalidValidExtendedEncapsulationProtocolIdentifiers));
    }

    #[test]
    fn encapsulates_one_octet_idle_packet() {
        let mut buffer = [0u8; 8];
        let encapsulation_request = encapsulation_request(&[], 0b000, None, None);

        match encapsulation_function(LengthOfLength::Absent).encapsulate(&encapsulation_request, &mut buffer) {
            Ok(encapsulation_packet) => assert_eq!(encapsulation_packet.buffer, &[0b1110_0000]),
            Err(encapsulation_function_error) => panic!("encapsulation failed: {:?}", encapsulation_function_error),
        }
    }

    #[test]
    fn encapsulates_two_octet_packet_header() {
        let mut buffer = [0u8; 8];
        let encapsulation_request = encapsulation_request(&[0xDE, 0xAD], 0b010, None, None);

        match encapsulation_function(LengthOfLength::OneOctet).encapsulate(&encapsulation_request, &mut buffer) {
            Ok(encapsulation_packet) => assert_eq!(encapsulation_packet.buffer, &[0b1110_1001, 0x04, 0xDE, 0xAD]),
            Err(encapsulation_function_error) => panic!("encapsulation failed: {:?}", encapsulation_function_error),
        }
    }

    #[test]
    fn encapsulates_eight_octet_packet_header() {
        let mut buffer = [0u8; 16];
        let encapsulation_request = encapsulation_request(&[0xBE, 0xEF], 0b110, Some(0b0011), Some(0b1001));

        match encapsulation_function(LengthOfLength::FourOctets).encapsulate(&encapsulation_request, &mut buffer) {
            Ok(encapsulation_packet) => assert_eq!(encapsulation_packet.buffer, &[0b1111_1011, 0b1001_0011, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0A, 0xBE, 0xEF]),
            Err(encapsulation_function_error) => panic!("encapsulation failed: {:?}", encapsulation_function_error),
        }
    }

    #[test]
    fn rejects_data_unit_violating_size_limits() {
        let mut buffer = [0u8; 32];
        let encapsulation_request = encapsulation_request(&[0u8; 17], 0b010, None, None);

        assert_eq!(encapsulation_function(LengthOfLength::TwoOctets).encapsulate(&encapsulation_request, &mut buffer).err(), Some(EncapsulationFunctionError::InvalidDataUnitLength));
    }

    #[test]
    fn rejects_invalid_encapsulation_protocol_identifiers() {
        let mut buffer = [0u8; 32];

        assert_eq!(encapsulation_function(LengthOfLength::TwoOctets).encapsulate(&encapsulation_request(&[0xAA], 0b001, None, None), &mut buffer).err(), Some(EncapsulationFunctionError::InvalidEncapsulationProtocolIdentifier));
        assert_eq!(encapsulation_function(LengthOfLength::TwoOctets).encapsulate(&encapsulation_request(&[0xAA], 0b110, Some(0b0100), None), &mut buffer).err(), Some(EncapsulationFunctionError::InvalidEncapsulationProtocolIdentifierExtension));
    }

    #[test]
    fn rejects_fields_absent_from_packet_header() {
        let mut buffer = [0u8; 32];

        assert_eq!(encapsulation_function(LengthOfLength::OneOctet).encapsulate(&encapsulation_request(&[0xAA], 0b010, None, Some(0b0001)), &mut buffer).err(), Some(EncapsulationFunctionError::PacketHeaderError(PacketHeaderError::InvalidLength)));
        assert_eq!(encapsulation_function(LengthOfLength::OneOctet).encapsulate(&encapsulation_request(&[0xAA], 0b110, Some(0b0011), None), &mut buffer).err(), Some(EncapsulationFunctionError::PacketHeaderError(PacketHeaderError::InvalidLength)));
    }

    #[test]
    fn rejects_packet_length_exceeding_maximum() {
        let mut buffer = [0u8; 8];

        assert_eq!(encapsulation_function(LengthOfLength::Absent).encapsulate(&encapsulation_request(&[0xAA], 0b010, None, None), &mut buffer).err(), Some(EncapsulationFunctionError::PacketLengthExceedsMaximum));
    }

    #[test]
    fn rejects_absent_encapsulated_data_field_not_idle() {
        let mut buffer = [0u8; 8];

        assert_eq!(encapsulation_function(LengthOfLength::OneOctet).encapsulate(&encapsulation_request(&[], 0b010, None, None), &mut buffer).err(), Some(EncapsulationFunctionError::EncapsulationPacketError(EncapsulationPacketError::AbsentEncapsulatedDataFieldNotIdle)));
    }

    #[test]
    fn rejects_small_buffer() {
        let mut buffer = [0u8; 3];

        assert_eq!(encapsulation_function(LengthOfLength::OneOctet).encapsulate(&encapsulation_request(&[0xAA, 0xBB], 0b010, None, None), &mut buffer).err(), Some(EncapsulationFunctionError::BufferTooSmall));
    }
}
