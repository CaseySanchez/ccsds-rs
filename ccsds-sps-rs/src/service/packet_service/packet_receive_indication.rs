pub use crate::service::packet_service::PacketServiceError;
pub use crate::service::packet_service::PacketServiceParameters;
pub use crate::service::packet_service::ServiceClass;

use crate::service::packet_service::validate_channel;

/// CCSDS 851.0-M-1 - 3.2.3 PACKET_RECEIVE.indication
pub struct PacketReceiveIndication<Parameters: PacketServiceParameters, Data> {
    pub packet_source_service_access_point_address: Parameters::ServiceAccessPointAddress,
    pub packet_destination_service_access_point_address: Parameters::ServiceAccessPointAddress,
    pub service_class: Option<ServiceClass>,
    pub channel: Option<Parameters::Channel>,
    pub data: Data,
}

impl<Parameters: PacketServiceParameters, Data: AsRef<[u8]>> PacketReceiveIndication<Parameters, Data> {
    /// CCSDS 851.0-M-1 - 3.2.3.2 Semantics
    pub fn new(packet_source_service_access_point_address: Parameters::ServiceAccessPointAddress, packet_destination_service_access_point_address: Parameters::ServiceAccessPointAddress, service_class: Option<ServiceClass>, channel: Option<Parameters::Channel>, data: Data) -> Result<Self, PacketServiceError> {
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
    use crate::service::packet_service::test::TestParameters;

    #[test]
    fn accepts_channel_for_guaranteed_service_class() {
        let buffer = [0xDE, 0xAD];

        assert!(PacketReceiveIndication::<TestParameters, _>::new(1, 2, Some(ServiceClass::Guaranteed), Some(4), buffer.as_slice()).is_ok());
    }

    #[test]
    fn rejects_channel_for_assured_service_class() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(PacketReceiveIndication::<TestParameters, _>::new(1, 2, Some(ServiceClass::Assured), Some(4), buffer.as_slice()).err(), Some(PacketServiceError::ChannelNotPermitted));
    }
}
