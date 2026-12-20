use crate::service::packet_service::primitive::packet_failure_indication::PacketFailureIndication;
use crate::service::packet_service::primitive::packet_receive_indication::PacketReceiveIndication;

/// CCSDS 851.0-M-1 - 3 Subnetwork Packet Service
pub trait PacketServiceUser<ServiceAccessPointAddress> {
    type Error;

    /// CCSDS 851.0-M-1 - 3.2.3 PACKET_RECEIVE.indication
    fn packet_receive_indication<Channel, Data: AsRef<[u8]>>(&mut self, packet_receive_indication: PacketReceiveIndication<ServiceAccessPointAddress, Channel, Data>) -> Result<(), Self::Error>;

    /// CCSDS 851.0-M-1 - 3.2.4 PACKET_FAILURE.indication
    fn packet_failure_indication<FailureMetadata>(&mut self, packet_failure_indication: PacketFailureIndication<ServiceAccessPointAddress, FailureMetadata>) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod test {
    use crate::service::packet_service::packet_service_user::PacketServiceUser;
    use crate::service::packet_service::primitive::packet_failure_indication::PacketFailureIndication;
    use crate::service::packet_service::primitive::packet_receive_indication::PacketReceiveIndication;

    struct RecordingUser {
        data: [u8; 2],
        failed_packet_destination_service_access_point_address: Option<u8>,
    }

    impl PacketServiceUser<u8> for RecordingUser {
        type Error = ();

        fn packet_receive_indication<Channel, Data: AsRef<[u8]>>(&mut self, packet_receive_indication: PacketReceiveIndication<u8, Channel, Data>) -> Result<(), Self::Error> {
            self.data.copy_from_slice(packet_receive_indication.data.as_ref());

            Ok(())
        }

        fn packet_failure_indication<FailureMetadata>(&mut self, packet_failure_indication: PacketFailureIndication<u8, FailureMetadata>) -> Result<(), Self::Error> {
            self.failed_packet_destination_service_access_point_address = Some(packet_failure_indication.packet_destination_service_access_point_address);

            Ok(())
        }
    }

    #[test]
    fn accepts_indications() {
        let mut user = RecordingUser { data: [0; 2], failed_packet_destination_service_access_point_address: None };
        let buffer = [0xDE, 0xAD];

        match PacketReceiveIndication::<u8, u8, _>::new(0x01, 0x02, None, None, buffer.as_slice()) {
            Ok(packet_receive_indication) => assert_eq!(user.packet_receive_indication(packet_receive_indication), Ok(())),
            Err(packet_service_error) => panic!("invalid packet receive indication: {:?}", packet_service_error),
        }

        assert_eq!(user.packet_failure_indication(PacketFailureIndication::new(0x01u8, 0x03u8, 0x0A)), Ok(()));
        assert_eq!(user.data, [0xDE, 0xAD]);
        assert_eq!(user.failed_packet_destination_service_access_point_address, Some(0x03));
    }
}
