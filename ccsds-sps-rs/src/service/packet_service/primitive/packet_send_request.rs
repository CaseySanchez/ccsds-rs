pub use crate::service::packet_service::PacketServiceError;
pub use crate::service::packet_service::ServiceClass;

use crate::service::packet_service::validate_channel;

/// CCSDS 851.0-M-1 - 3.2.2 PACKET_SEND.request
pub struct PacketSendRequest<ServiceAccessPointAddress, Priority, Channel, Data> {
    pub packet_source_service_access_point_address: ServiceAccessPointAddress,
    pub packet_destination_service_access_point_address: ServiceAccessPointAddress,
    pub service_class: Option<ServiceClass>,
    pub priority: Option<Priority>,
    pub channel: Option<Channel>,
    pub data: Data,
}

impl<ServiceAccessPointAddress, Priority, Channel, Data: AsRef<[u8]>> PacketSendRequest<ServiceAccessPointAddress, Priority, Channel, Data> {
    /// CCSDS 851.0-M-1 - 3.2.2.2 Semantics
    pub fn new(packet_source_service_access_point_address: ServiceAccessPointAddress, packet_destination_service_access_point_address: ServiceAccessPointAddress, service_class: Option<ServiceClass>, priority: Option<Priority>, channel: Option<Channel>, data: Data) -> Result<Self, PacketServiceError> {
        if let Err(packet_service_error) = validate_channel(service_class, channel.is_some()) {
            return Err(packet_service_error);
        }

        Ok(Self {
            packet_source_service_access_point_address,
            packet_destination_service_access_point_address,
            service_class,
            priority,
            channel,
            data,
        })
    }

    /// CCSDS 851.0-M-1 - 3.1.5.2 Possible Values of the Service Class
    pub fn validate_maximum_transmission_unit(&self, maximum_transmission_unit: usize) -> Result<(), PacketServiceError> {
        if self.data.as_ref().len() > maximum_transmission_unit {
            return Err(PacketServiceError::DataExceedsMaximumTransmissionUnit);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::service::packet_service::PacketServiceError;
    use crate::service::packet_service::ServiceClass;
    use crate::service::packet_service::primitive::packet_send_request::PacketSendRequest;

    #[test]
    fn accepts_parameters_supplied_by_management() {
        let buffer = [0xDE, 0xAD];

        assert!(PacketSendRequest::<u8, u8, u8, _>::new(1, 2, None, None, None, buffer.as_slice()).is_ok());
    }

    #[test]
    fn accepts_channel_for_reserved_service_class() {
        let buffer = [0xDE, 0xAD];

        assert!(PacketSendRequest::<u8, u8, u8, _>::new(1, 2, Some(ServiceClass::Reserved), Some(3), Some(4), buffer.as_slice()).is_ok());
    }

    #[test]
    fn rejects_channel_for_best_effort_service_class() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(PacketSendRequest::<u8, u8, u8, _>::new(1, 2, Some(ServiceClass::BestEffort), Some(3), Some(4), buffer.as_slice()).err(), Some(PacketServiceError::ChannelNotPermitted));
    }

    #[test]
    fn validates_maximum_transmission_unit() {
        let buffer = [0xDE, 0xAD, 0xBE];

        match PacketSendRequest::<u8, u8, u8, _>::new(1, 2, None, None, None, buffer.as_slice()) {
            Ok(packet_send_request) => {
                assert_eq!(packet_send_request.validate_maximum_transmission_unit(3), Ok(()));
                assert_eq!(packet_send_request.validate_maximum_transmission_unit(2), Err(PacketServiceError::DataExceedsMaximumTransmissionUnit));
            },
            Err(packet_service_error) => panic!("invalid packet send request: {:?}", packet_service_error),
        }
    }
}
