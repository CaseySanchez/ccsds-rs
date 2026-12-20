pub use crate::service::device_discovery_service::DeviceDiscoveryServiceParameters;

/// CCSDS 854.0-M-1 - 3.2.2 DEVICE_DISCOVERY.request
pub struct DeviceDiscoveryRequest<Parameters: DeviceDiscoveryServiceParameters> {
    pub device_discovery_service_access_point_address: Parameters::DeviceDiscoveryServiceAccessPointAddress,
}

#[cfg(test)]
mod test {
    use crate::service::device_discovery_service::primitive::device_discovery_request::DeviceDiscoveryRequest;
    use crate::service::device_discovery_service::test::TestParameters;

    #[test]
    fn carries_parameters() {
        let device_discovery_request = DeviceDiscoveryRequest::<TestParameters> {
            device_discovery_service_access_point_address: 0x01,
        };

        assert_eq!(device_discovery_request.device_discovery_service_access_point_address, 0x01);
    }
}
