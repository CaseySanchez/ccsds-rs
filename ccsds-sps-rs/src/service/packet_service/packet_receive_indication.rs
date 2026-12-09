pub use crate::service::packet_service::PacketServiceError;
pub use crate::service::packet_service::ServiceClass;
pub use crate::service_data_unit::data::data::Data;

use crate::service::packet_service::validate_channel;

/// CCSDS 851.0-M-1 - 3.2.3 PACKET_RECEIVE.indication
pub struct PacketReceiveIndication<'a, ServiceAccessPointAddress, Channel> {
    pub packet_source_service_access_point_address: ServiceAccessPointAddress,
    pub packet_destination_service_access_point_address: ServiceAccessPointAddress,
    pub service_class: Option<ServiceClass>,
    pub channel: Option<Channel>,
    pub data: Data<'a>,
}

impl<'a, ServiceAccessPointAddress, Channel> PacketReceiveIndication<'a, ServiceAccessPointAddress, Channel> {
    /// CCSDS 851.0-M-1 - 3.2.3.2 Semantics
    pub fn new(packet_source_service_access_point_address: ServiceAccessPointAddress, packet_destination_service_access_point_address: ServiceAccessPointAddress, service_class: Option<ServiceClass>, channel: Option<Channel>, data: Data<'a>) -> Result<Self, PacketServiceError> {
        if let Err(packet_service_error) = validate_channel(service_class, channel.is_some()) {
            return Err(packet_service_error);
        }

        Ok(Self {
            packet_source_service_access_point_address,
            packet_destination_service_access_point_address,
            service_class,
            channel,
            data,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::service::packet_service::PacketServiceError;
    use crate::service::packet_service::ServiceClass;
    use crate::service::packet_service::packet_receive_indication::PacketReceiveIndication;
    use crate::service_data_unit::data::data::Data;

    #[test]
    fn accepts_channel_for_guaranteed_service_class() {
        let buffer = [0xDE, 0xAD];

        assert!(PacketReceiveIndication::<u8, u8>::new(1, 2, Some(ServiceClass::Guaranteed), Some(4), Data::new(&buffer)).is_ok());
    }

    #[test]
    fn rejects_channel_for_assured_service_class() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(PacketReceiveIndication::<u8, u8>::new(1, 2, Some(ServiceClass::Assured), Some(4), Data::new(&buffer)).err(), Some(PacketServiceError::ChannelNotPermitted));
    }
}
