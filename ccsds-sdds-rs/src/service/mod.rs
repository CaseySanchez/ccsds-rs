pub mod device_discovery_service;

#[cfg(test)]
mod test {
    use crate::service::device_discovery_service::device_discovery_service_provider::DeviceDiscoveryServiceProvider;
    use crate::service::device_discovery_service::device_discovery_service_user::DeviceDiscoveryServiceUser;
    use crate::service::device_discovery_service::primitive::device_discovery_indication::DeviceDiscoveryIndication;
    use crate::service::device_discovery_service::primitive::device_discovery_loss_indication::DeviceDiscoveryLossIndication;
    use crate::service::device_discovery_service::primitive::device_discovery_request::DeviceDiscoveryRequest;
    use crate::service::device_discovery_service::test::TestParameters;

    struct TestUser {
        discovered_device_addresses: [Option<u16>; 2],
        discovered_count: usize,
        lost_device_address: Option<u16>,
    }

    impl DeviceDiscoveryServiceUser<TestParameters> for TestUser {
        type Error = ();

        fn device_discovery_indication(&mut self, device_discovery_indication: DeviceDiscoveryIndication<TestParameters>) -> Result<(), Self::Error> {
            match self.discovered_device_addresses.get_mut(self.discovered_count) {
                Some(discovered_device_address) => *discovered_device_address = Some(device_discovery_indication.device_address),
                None => return Err(()),
            }

            self.discovered_count += 1;

            Ok(())
        }

        fn device_discovery_loss_indication(&mut self, device_discovery_loss_indication: DeviceDiscoveryLossIndication<TestParameters>) -> Result<(), Self::Error> {
            self.lost_device_address = Some(device_discovery_loss_indication.device_address);

            Ok(())
        }
    }

    struct TestSubnetwork<'u> {
        device_addresses: [u16; 2],
        user: &'u mut TestUser,
    }

    impl TestSubnetwork<'_> {
        fn lose_device(&mut self, device_discovery_service_access_point_address: u8, device_address: u16) -> Result<(), ()> {
            self.user.device_discovery_loss_indication(DeviceDiscoveryLossIndication { device_discovery_service_access_point_address, device_address, device_metadata: None })
        }
    }

    impl DeviceDiscoveryServiceProvider<TestParameters> for TestSubnetwork<'_> {
        type Error = ();

        fn device_discovery_request(&mut self, device_discovery_request: &DeviceDiscoveryRequest<TestParameters>) -> Result<(), Self::Error> {
            for device_address in self.device_addresses {
                let device_metadata = u32::from(device_address);

                let device_discovery_indication = DeviceDiscoveryIndication {
                    device_discovery_service_access_point_address: device_discovery_request.device_discovery_service_access_point_address,
                    device_address,
                    device_metadata: Some(device_metadata),
                };

                if let Err(user_error) = self.user.device_discovery_indication(device_discovery_indication) {
                    return Err(user_error);
                }
            }

            Ok(())
        }
    }

    #[test]
    fn discovers_and_loses_devices_end_to_end() {
        let mut user = TestUser { discovered_device_addresses: [None, None], discovered_count: 0, lost_device_address: None };
        let mut subnetwork = TestSubnetwork { device_addresses: [0x0010, 0x0020], user: &mut user };

        assert_eq!(subnetwork.device_discovery_request(&DeviceDiscoveryRequest { device_discovery_service_access_point_address: 0x01 }), Ok(()));
        assert_eq!(subnetwork.lose_device(0x01, 0x0020), Ok(()));
        assert_eq!(user.discovered_device_addresses, [Some(0x0010), Some(0x0020)]);
        assert_eq!(user.lost_device_address, Some(0x0020));
    }
}
