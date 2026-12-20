pub mod packet_service;

#[cfg(test)]
mod test {
    use crate::service::packet_service::PacketServiceError;
    use crate::service::packet_service::ServiceClass;
    use crate::service::packet_service::packet_service_provider::PacketServiceProvider;
    use crate::service::packet_service::packet_service_user::PacketServiceUser;
    use crate::service::packet_service::primitive::packet_failure_indication::PacketFailureIndication;
    use crate::service::packet_service::primitive::packet_receive_indication::PacketReceiveIndication;
    use crate::service::packet_service::primitive::packet_send_request::PacketSendRequest;

    struct TestUser {
        data: [u8; 4],
        packet_source_service_access_point_address: Option<u8>,
        failed: bool,
    }

    impl PacketServiceUser<u8> for TestUser {
        type Error = ();

        fn packet_receive_indication<Channel, Data: AsRef<[u8]>>(&mut self, packet_receive_indication: PacketReceiveIndication<u8, Channel, Data>) -> Result<(), Self::Error> {
            self.data.copy_from_slice(packet_receive_indication.data.as_ref());
            self.packet_source_service_access_point_address = Some(packet_receive_indication.packet_source_service_access_point_address);

            Ok(())
        }

        fn packet_failure_indication<FailureMetadata>(&mut self, _packet_failure_indication: PacketFailureIndication<u8, FailureMetadata>) -> Result<(), Self::Error> {
            self.failed = true;

            Ok(())
        }
    }

    struct TestSubnetwork<'u> {
        maximum_transmission_unit: usize,
        user: &'u mut TestUser,
    }

    #[derive(Debug, PartialEq, Eq)]
    enum TestSubnetworkError {
        PacketServiceError(PacketServiceError),
        UserError(()),
    }

    impl PacketServiceProvider<u8> for TestSubnetwork<'_> {
        type Error = TestSubnetworkError;

        fn packet_send_request<Priority, Channel, Data: AsRef<[u8]>>(&mut self, packet_send_request: &PacketSendRequest<u8, Priority, Channel, Data>) -> Result<(), Self::Error> {
            if let Err(packet_service_error) = packet_send_request.validate_maximum_transmission_unit(self.maximum_transmission_unit) {
                return Err(TestSubnetworkError::PacketServiceError(packet_service_error));
            }

            let packet_receive_indication = match PacketReceiveIndication::<u8, Channel, &[u8]>::new(packet_send_request.packet_source_service_access_point_address, packet_send_request.packet_destination_service_access_point_address, packet_send_request.service_class, None, packet_send_request.data.as_ref()) {
                Ok(packet_receive_indication) => packet_receive_indication,
                Err(packet_service_error) => return Err(TestSubnetworkError::PacketServiceError(packet_service_error)),
            };

            match self.user.packet_receive_indication(packet_receive_indication) {
                Ok(()) => Ok(()),
                Err(user_error) => Err(TestSubnetworkError::UserError(user_error)),
            }
        }
    }

    #[test]
    fn transfers_data_end_to_end() {
        let mut user = TestUser { data: [0; 4], packet_source_service_access_point_address: None, failed: false };
        let mut subnetwork = TestSubnetwork { maximum_transmission_unit: 4, user: &mut user };
        let data = [0xDE, 0xAD, 0xBE, 0xEF];

        match PacketSendRequest::new(0x01u8, 0x02u8, Some(ServiceClass::Reserved), Some(0u8), Some(7u8), data.as_slice()) {
            Ok(packet_send_request) => assert_eq!(subnetwork.packet_send_request(&packet_send_request), Ok(())),
            Err(packet_service_error) => panic!("invalid packet send request: {:?}", packet_service_error),
        }

        assert_eq!(user.data, data);
        assert_eq!(user.packet_source_service_access_point_address, Some(0x01));
        assert!(!user.failed);
    }

    #[test]
    fn rejects_data_exceeding_maximum_transmission_unit_end_to_end() {
        let mut user = TestUser { data: [0; 4], packet_source_service_access_point_address: None, failed: false };
        let mut subnetwork = TestSubnetwork { maximum_transmission_unit: 3, user: &mut user };
        let data = [0xDE, 0xAD, 0xBE, 0xEF];

        match PacketSendRequest::new(0x01u8, 0x02u8, None, Some(0u8), None::<u8>, data.as_slice()) {
            Ok(packet_send_request) => assert_eq!(subnetwork.packet_send_request(&packet_send_request), Err(TestSubnetworkError::PacketServiceError(PacketServiceError::DataExceedsMaximumTransmissionUnit))),
            Err(packet_service_error) => panic!("invalid packet send request: {:?}", packet_service_error),
        }

        assert_eq!(user.data, [0; 4]);
    }
}
