pub use crate::function::ServiceAccessPoint;
pub use crate::function::de_encapsulation_function::DeEncapsulationFunctionError;
pub use crate::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;

use crate::protocol_data_unit::encapsulation_packet::encapsulation_packet::EncapsulationPacket;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE;
use crate::service_data_unit::data_unit::data_unit::DataUnit;

/// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
pub struct DeEncapsulationFunction<'c, SpaceDataLinkProtocolChannel> {
    pub service_access_points: &'c [ServiceAccessPoint<SpaceDataLinkProtocolChannel>],
}

impl<'c, SpaceDataLinkProtocolChannel: PartialEq> DeEncapsulationFunction<'c, SpaceDataLinkProtocolChannel> {
    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn new(service_access_points: &'c [ServiceAccessPoint<SpaceDataLinkProtocolChannel>]) -> Self {
        Self { service_access_points }
    }

    /// CCSDS 133.1-B-3 - 4.3 Protocol Procedures at the Receiving End
    pub fn de_encapsulate<'a>(&self, buffer: &'a [u8], space_data_link_protocol_channel: SpaceDataLinkProtocolChannel) -> Result<Option<EncapsulationIndication<'a, SpaceDataLinkProtocolChannel>>, DeEncapsulationFunctionError> {
        let encapsulation_packet = match EncapsulationPacket::new(buffer) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(encapsulation_packet_error) => return Err(DeEncapsulationFunctionError::EncapsulationPacketError(encapsulation_packet_error)),
        };

        if let Err(encapsulation_packet_error) = encapsulation_packet.validate() {
            return Err(DeEncapsulationFunctionError::EncapsulationPacketError(encapsulation_packet_error));
        }

        let encapsulation_protocol_identifier = encapsulation_packet.packet_header.encapsulation_protocol_identifier();

        if encapsulation_protocol_identifier == ENCAPSULATION_PROTOCOL_IDENTIFIER_IDLE {
            return Ok(None);
        }

        let encapsulation_protocol_identifier_extension = if encapsulation_protocol_identifier == ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED {
            encapsulation_packet.packet_header.encapsulation_protocol_identifier_extension()
        } else {
            None
        };

        let service_access_point_found = self.service_access_points.iter().any(|service_access_point| {
            service_access_point.space_data_link_protocol_channel == space_data_link_protocol_channel && service_access_point.encapsulation_protocol_identifier == encapsulation_protocol_identifier && service_access_point.encapsulation_protocol_identifier_extension == encapsulation_protocol_identifier_extension
        });

        if !service_access_point_found {
            return Err(DeEncapsulationFunctionError::UnmanagedServiceAccessPoint);
        }

        let encapsulated_data_field = match encapsulation_packet.encapsulated_data_field {
            Some(encapsulated_data_field) => encapsulated_data_field.buffer,
            None => &[],
        };

        let data_unit = match DataUnit::new(encapsulated_data_field) {
            Ok(data_unit) => data_unit,
            Err(data_unit_error) => return Err(DeEncapsulationFunctionError::DataUnitError(data_unit_error)),
        };

        match EncapsulationIndication::new(data_unit, space_data_link_protocol_channel, encapsulation_protocol_identifier, encapsulation_protocol_identifier_extension) {
            Ok(encapsulation_indication) => Ok(Some(encapsulation_indication)),
            Err(encapsulation_service_error) => Err(DeEncapsulationFunctionError::EncapsulationServiceError(encapsulation_service_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::ServiceAccessPoint;
    use crate::function::de_encapsulation_function::DeEncapsulationFunctionError;
    use crate::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
    use crate::protocol_data_unit::encapsulation_packet::EncapsulationPacketError;

    const SERVICE_ACCESS_POINTS: [ServiceAccessPoint<u16>; 2] = [
        ServiceAccessPoint {
            space_data_link_protocol_channel: 7,
            encapsulation_protocol_identifier: 0b010,
            encapsulation_protocol_identifier_extension: None,
        },
        ServiceAccessPoint {
            space_data_link_protocol_channel: 7,
            encapsulation_protocol_identifier: 0b110,
            encapsulation_protocol_identifier_extension: Some(0b0011),
        },
    ];

    #[test]
    fn de_encapsulates_data_unit() {
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);
        let buffer = [0b1110_1001, 0x04, 0xDE, 0xAD];

        let encapsulation_indication = match de_encapsulation_function.de_encapsulate(&buffer, 7) {
            Ok(Some(encapsulation_indication)) => encapsulation_indication,
            Ok(None) => panic!("missing encapsulation indication"),
            Err(de_encapsulation_function_error) => panic!("de-encapsulation failed: {:?}", de_encapsulation_function_error),
        };

        assert_eq!(encapsulation_indication.data_unit.buffer, &[0xDE, 0xAD]);
        assert_eq!(encapsulation_indication.space_data_link_protocol_channel, 7);
        assert_eq!(encapsulation_indication.encapsulation_protocol_identifier, 0b010);
        assert_eq!(encapsulation_indication.encapsulation_protocol_identifier_extension, None);
    }

    #[test]
    fn de_encapsulates_data_unit_identified_by_extended_encapsulation_protocol_identifier() {
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);
        let buffer = [0b1111_1010, 0b0000_0011, 0x00, 0x05, 0xAA];

        let encapsulation_indication = match de_encapsulation_function.de_encapsulate(&buffer, 7) {
            Ok(Some(encapsulation_indication)) => encapsulation_indication,
            Ok(None) => panic!("missing encapsulation indication"),
            Err(de_encapsulation_function_error) => panic!("de-encapsulation failed: {:?}", de_encapsulation_function_error),
        };

        assert_eq!(encapsulation_indication.data_unit.buffer, &[0xAA]);
        assert_eq!(encapsulation_indication.encapsulation_protocol_identifier, 0b110);
        assert_eq!(encapsulation_indication.encapsulation_protocol_identifier_extension, Some(0b0011));
    }

    #[test]
    fn discards_idle_packets() {
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);

        assert!(matches!(de_encapsulation_function.de_encapsulate(&[0b1110_0000], 7), Ok(None)));
        assert!(matches!(de_encapsulation_function.de_encapsulate(&[0b1110_0001, 0x03, 0x00], 7), Ok(None)));
    }

    #[test]
    fn rejects_unmanaged_service_access_point() {
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);

        assert!(matches!(de_encapsulation_function.de_encapsulate(&[0b1110_1001, 0x03, 0xAA], 8), Err(DeEncapsulationFunctionError::UnmanagedServiceAccessPoint)));
        assert!(matches!(de_encapsulation_function.de_encapsulate(&[0b1110_0101, 0x03, 0xAA], 7), Err(DeEncapsulationFunctionError::UnmanagedServiceAccessPoint)));
    }

    #[test]
    fn rejects_invalid_encapsulation_packet() {
        let de_encapsulation_function = DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS);

        assert!(matches!(de_encapsulation_function.de_encapsulate(&[0b1110_1001, 0x05, 0xAA], 7), Err(DeEncapsulationFunctionError::EncapsulationPacketError(EncapsulationPacketError::PacketLengthMismatch))));
    }
}
