pub use crate::service::device_discovery_service::DeviceDiscoveryServiceParameters;

/// CCSDS 854.0-M-1 - 3.2.3 DEVICE_DISCOVERY.indication
pub struct DeviceDiscoveryIndication<Parameters: DeviceDiscoveryServiceParameters> {
    pub device_discovery_service_access_point_address: Parameters::DeviceDiscoveryServiceAccessPointAddress,
    pub device_address: Parameters::DeviceAddress,
    pub device_metadata: Option<Parameters::DeviceMetadata>,
}
