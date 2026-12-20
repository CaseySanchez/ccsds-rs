use crate::service::device_discovery_service::DeviceDiscoveryServiceParameters;
use crate::service::device_discovery_service::primitive::device_discovery_request::DeviceDiscoveryRequest;

/// CCSDS 854.0-M-1 - 3 Subnetwork Device Discovery Service
pub trait DeviceDiscoveryServiceProvider<Parameters: DeviceDiscoveryServiceParameters> {
    type Error;

    /// CCSDS 854.0-M-1 - 3.2.2 DEVICE_DISCOVERY.request
    fn device_discovery_request(&mut self, device_discovery_request: &DeviceDiscoveryRequest<Parameters>) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod test {
    use crate::service::device_discovery_service::device_discovery_service_provider::DeviceDiscoveryServiceProvider;
    use crate::service::device_discovery_service::primitive::device_discovery_request::DeviceDiscoveryRequest;
    use crate::service::device_discovery_service::test::TestParameters;

    struct RecordingProvider {
        device_discovery_service_access_point_address: Option<u8>,
    }

    impl DeviceDiscoveryServiceProvider<TestParameters> for RecordingProvider {
        type Error = ();

        fn device_discovery_request(&mut self, device_discovery_request: &DeviceDiscoveryRequest<TestParameters>) -> Result<(), Self::Error> {
            self.device_discovery_service_access_point_address = Some(device_discovery_request.device_discovery_service_access_point_address);

            Ok(())
        }
    }

    #[test]
    fn accepts_device_discovery_request() {
        let mut provider = RecordingProvider { device_discovery_service_access_point_address: None };

        assert_eq!(provider.device_discovery_request(&DeviceDiscoveryRequest { device_discovery_service_access_point_address: 0x01 }), Ok(()));
        assert_eq!(provider.device_discovery_service_access_point_address, Some(0x01));
    }
}
