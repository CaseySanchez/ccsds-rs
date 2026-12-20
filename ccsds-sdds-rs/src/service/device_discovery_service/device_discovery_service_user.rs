use crate::service::device_discovery_service::DeviceDiscoveryServiceParameters;
use crate::service::device_discovery_service::primitive::device_discovery_indication::DeviceDiscoveryIndication;
use crate::service::device_discovery_service::primitive::device_discovery_loss_indication::DeviceDiscoveryLossIndication;

/// CCSDS 854.0-M-1 - 3 Subnetwork Device Discovery Service
pub trait DeviceDiscoveryServiceUser<Parameters: DeviceDiscoveryServiceParameters> {
    type Error;

    /// CCSDS 854.0-M-1 - 3.2.3 DEVICE_DISCOVERY.indication
    fn device_discovery_indication(&mut self, device_discovery_indication: DeviceDiscoveryIndication<Parameters>) -> Result<(), Self::Error>;

    /// CCSDS 854.0-M-1 - 3.2.4 DEVICE_DISCOVERY_LOSS.indication
    fn device_discovery_loss_indication(&mut self, device_discovery_loss_indication: DeviceDiscoveryLossIndication<Parameters>) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod test {
    use crate::service::device_discovery_service::device_discovery_service_user::DeviceDiscoveryServiceUser;
    use crate::service::device_discovery_service::primitive::device_discovery_indication::DeviceDiscoveryIndication;
    use crate::service::device_discovery_service::primitive::device_discovery_loss_indication::DeviceDiscoveryLossIndication;
    use crate::service::device_discovery_service::test::TestParameters;

    struct RecordingUser {
        discovered_device_address: Option<u16>,
        lost_device_address: Option<u16>,
    }

    impl DeviceDiscoveryServiceUser<TestParameters> for RecordingUser {
        type Error = ();

        fn device_discovery_indication(&mut self, device_discovery_indication: DeviceDiscoveryIndication<TestParameters>) -> Result<(), Self::Error> {
            self.discovered_device_address = Some(device_discovery_indication.device_address);

            Ok(())
        }

        fn device_discovery_loss_indication(&mut self, device_discovery_loss_indication: DeviceDiscoveryLossIndication<TestParameters>) -> Result<(), Self::Error> {
            self.lost_device_address = Some(device_discovery_loss_indication.device_address);

            Ok(())
        }
    }

    #[test]
    fn accepts_device_discovery_and_loss_indications() {
        let mut user = RecordingUser { discovered_device_address: None, lost_device_address: None };

        assert_eq!(user.device_discovery_indication(DeviceDiscoveryIndication { device_discovery_service_access_point_address: 0x01, device_address: 0x0010, device_metadata: Some(0xDEAD) }), Ok(()));
        assert_eq!(user.device_discovery_loss_indication(DeviceDiscoveryLossIndication { device_discovery_service_access_point_address: 0x01, device_address: 0x0020, device_metadata: None }), Ok(()));
        assert_eq!(user.discovered_device_address, Some(0x0010));
        assert_eq!(user.lost_device_address, Some(0x0020));
    }
}
