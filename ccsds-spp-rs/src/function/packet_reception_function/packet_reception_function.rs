pub use crate::function::ServiceAccessPoint;
pub use crate::function::packet_reception_function::PacketReceptionFunctionError;
pub use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;

/// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
pub struct PacketReceptionFunction<'c> {
    pub service_access_points: &'c [ServiceAccessPoint],
}

impl<'c> PacketReceptionFunction<'c> {
    /// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
    pub fn new(service_access_points: &'c [ServiceAccessPoint]) -> Self {
        Self { service_access_points }
    }

    /// CCSDS 133.0-B-2 - 4.3.3 Packet Reception Function
    pub fn receive<'a>(&self, buffer: &'a [u8]) -> Result<(ServiceAccessPoint, SpacePacket<'a>), PacketReceptionFunctionError> {
        let space_packet = match SpacePacket::new(buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => return Err(PacketReceptionFunctionError::SpacePacketError(space_packet_error)),
        };

        if let Err(space_packet_error) = space_packet.validate() {
            return Err(PacketReceptionFunctionError::SpacePacketError(space_packet_error));
        }

        let application_process_identifier = space_packet.packet_primary_header().packet_identification().application_process_identifier();

        match self.service_access_points.iter().find(|service_access_point| service_access_point.application_process_identifier() == application_process_identifier) {
            Some(service_access_point) => Ok((*service_access_point, space_packet)),
            None => Err(PacketReceptionFunctionError::UnmanagedApplicationProcessIdentifier(application_process_identifier)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::ServiceAccessPoint;
    use crate::function::packet_reception_function::PacketReceptionFunctionError;
    use crate::function::packet_reception_function::packet_reception_function::PacketReceptionFunction;
    use crate::protocol_data_unit::space_packet::SpacePacketError;
    use crate::protocol_data_unit::space_packet::packet_primary_header::PacketPrimaryHeaderError;

    const SERVICE_ACCESS_POINTS: [ServiceAccessPoint; 2] = [
        ServiceAccessPoint::PacketService { application_process_identifier: 0x123 },
        ServiceAccessPoint::OctetStringService { application_process_identifier: 0x124 },
    ];

    #[test]
    fn demultiplexes_on_application_process_identifier() {
        let packet_reception_function = PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS);
        let packet_service_buffer = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE];
        let octet_string_service_buffer = [0x01, 0x24, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        match packet_reception_function.receive(&packet_service_buffer) {
            Ok((service_access_point, space_packet)) => {
                assert_eq!(service_access_point, SERVICE_ACCESS_POINTS[0]);
                assert_eq!(space_packet.buffer(), &packet_service_buffer);
            },
            Err(packet_reception_error) => panic!("packet reception failed: {:?}", packet_reception_error),
        }

        match packet_reception_function.receive(&octet_string_service_buffer) {
            Ok((service_access_point, space_packet)) => {
                assert_eq!(service_access_point, SERVICE_ACCESS_POINTS[1]);
                assert_eq!(space_packet.buffer(), &octet_string_service_buffer);
            },
            Err(packet_reception_error) => panic!("packet reception failed: {:?}", packet_reception_error),
        }
    }

    #[test]
    fn rejects_unmanaged_application_process_identifier() {
        let packet_reception_function = PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS);
        let buffer = [0x01, 0x25, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        assert_eq!(packet_reception_function.receive(&buffer).err(), Some(PacketReceptionFunctionError::UnmanagedApplicationProcessIdentifier(0x125)));
    }

    #[test]
    fn rejects_invalid_space_packet() {
        let packet_reception_function = PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS);
        let buffer = [0x21, 0x23, 0xC0, 0x00, 0x00, 0x00, 0xDE];

        assert_eq!(packet_reception_function.receive(&buffer).err(), Some(PacketReceptionFunctionError::SpacePacketError(SpacePacketError::PacketPrimaryHeaderError(PacketPrimaryHeaderError::InvalidPacketVersionNumber))));
    }
}
