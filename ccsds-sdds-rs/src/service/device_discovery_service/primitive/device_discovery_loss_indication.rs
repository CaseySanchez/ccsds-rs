pub use crate::service::device_discovery_service::DeviceDiscoveryServiceParameters;

/// CCSDS 854.0-M-1 - 3.2.4 DEVICE_DISCOVERY_LOSS.indication
pub struct DeviceDiscoveryLossIndication<Parameters: DeviceDiscoveryServiceParameters> {
    pub device_discovery_service_access_point_address: Parameters::DeviceDiscoveryServiceAccessPointAddress,
    pub device_address: Parameters::DeviceAddress,
    pub device_metadata: Option<Parameters::DeviceMetadata>,
}

#[cfg(test)]
mod test {
    use crate::service::device_discovery_service::primitive::device_discovery_loss_indication::DeviceDiscoveryLossIndication;
    use crate::service::device_discovery_service::test::TestParameters;

    #[test]
    fn carries_parameters() {
        let device_discovery_loss_indication = DeviceDiscoveryLossIndication::<TestParameters> {
            device_discovery_service_access_point_address: 0x01,
            device_address: 0x0010,
            device_metadata: Some(0xDEAD),
        };

        assert_eq!(device_discovery_loss_indication.device_discovery_service_access_point_address, 0x01);
        assert_eq!(device_discovery_loss_indication.device_address, 0x0010);
        assert_eq!(device_discovery_loss_indication.device_metadata, Some(0xDEAD));
    }
}
