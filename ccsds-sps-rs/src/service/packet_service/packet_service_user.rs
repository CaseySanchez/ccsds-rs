use crate::service::packet_service::PacketServiceParameters;
use crate::service::packet_service::packet_failure_indication::PacketFailureIndication;
use crate::service::packet_service::packet_receive_indication::PacketReceiveIndication;

/// CCSDS 851.0-M-1 - 3 Subnetwork Packet Service
pub trait PacketServiceUser<Parameters: PacketServiceParameters> {
    type Error;

    /// CCSDS 851.0-M-1 - 3.2.3 PACKET_RECEIVE.indication
    fn packet_receive_indication<Data: AsRef<[u8]>>(&mut self, packet_receive_indication: PacketReceiveIndication<Parameters, Data>) -> Result<(), Self::Error>;

    /// CCSDS 851.0-M-1 - 3.2.4 PACKET_FAILURE.indication
    fn packet_failure_indication(&mut self, packet_failure_indication: PacketFailureIndication<Parameters>) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod test {
    use crate::service::packet_service::packet_service_user::PacketServiceUser;
    use crate::service::packet_service::packet_failure_indication::PacketFailureIndication;
    use crate::service::packet_service::packet_receive_indication::PacketReceiveIndication;
    use crate::service::packet_service::test::TestParameters;

    struct RecordingUser {
        data: [u8; 2],
        failed_packet_destination_service_access_point_address: Option<u8>,
        failure_metadata: Option<u8>,
    }

    impl PacketServiceUser<TestParameters> for RecordingUser {
        type Error = ();

        fn packet_receive_indication<Data: AsRef<[u8]>>(&mut self, packet_receive_indication: PacketReceiveIndication<TestParameters, Data>) -> Result<(), Self::Error> {
            self.data.copy_from_slice(packet_receive_indication.data.as_ref());

            Ok(())
        }

        fn packet_failure_indication(&mut self, packet_failure_indication: PacketFailureIndication<TestParameters>) -> Result<(), Self::Error> {
            self.failed_packet_destination_service_access_point_address = Some(packet_failure_indication.packet_destination_service_access_point_address);
            self.failure_metadata = Some(packet_failure_indication.failure_metadata);

            Ok(())
        }
    }

    #[test]
    fn accepts_indications() {
        let mut user = RecordingUser { data: [0; 2], failed_packet_destination_service_access_point_address: None, failure_metadata: None };
        let buffer = [0xDE, 0xAD];

        match PacketReceiveIndication::<TestParameters, _>::new(0x01, 0x02, None, None, buffer.as_slice()) {
            Ok(packet_receive_indication) => assert_eq!(user.packet_receive_indication(packet_receive_indication), Ok(())),
            Err(packet_service_error) => panic!("invalid packet receive indication: {:?}", packet_service_error),
        }

        assert_eq!(user.packet_failure_indication(PacketFailureIndication::new(0x01, 0x03, 0x0A)), Ok(()));
        assert_eq!(user.data, [0xDE, 0xAD]);
        assert_eq!(user.failed_packet_destination_service_access_point_address, Some(0x03));
        assert_eq!(user.failure_metadata, Some(0x0A));
    }
}
