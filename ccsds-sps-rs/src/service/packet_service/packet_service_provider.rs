use crate::service::packet_service::primitive::packet_send_request::PacketSendRequest;

/// CCSDS 851.0-M-1 - 3 Subnetwork Packet Service
pub trait PacketServiceProvider<ServiceAccessPointAddress> {
    type Error;

    /// CCSDS 851.0-M-1 - 3.2.2 PACKET_SEND.request
    fn packet_send_request<Priority, Channel, Data: AsRef<[u8]>>(&mut self, packet_send_request: &PacketSendRequest<ServiceAccessPointAddress, Priority, Channel, Data>) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod test {
    use crate::service::packet_service::packet_service_provider::PacketServiceProvider;
    use crate::service::packet_service::primitive::packet_send_request::PacketSendRequest;

    struct RecordingProvider {
        packet_destination_service_access_point_address: Option<u8>,
    }

    impl PacketServiceProvider<u8> for RecordingProvider {
        type Error = ();

        fn packet_send_request<Priority, Channel, Data: AsRef<[u8]>>(&mut self, packet_send_request: &PacketSendRequest<u8, Priority, Channel, Data>) -> Result<(), Self::Error> {
            self.packet_destination_service_access_point_address = Some(packet_send_request.packet_destination_service_access_point_address);

            Ok(())
        }
    }

    #[test]
    fn accepts_packet_send_request() {
        let mut provider = RecordingProvider { packet_destination_service_access_point_address: None };
        let buffer = [0xDE, 0xAD];

        match PacketSendRequest::<u8, u8, u8, _>::new(0x01, 0x02, None, None, None, buffer.as_slice()) {
            Ok(packet_send_request) => assert_eq!(provider.packet_send_request(&packet_send_request), Ok(())),
            Err(packet_service_error) => panic!("invalid packet send request: {:?}", packet_service_error),
        }

        assert_eq!(provider.packet_destination_service_access_point_address, Some(0x02));
    }
}
