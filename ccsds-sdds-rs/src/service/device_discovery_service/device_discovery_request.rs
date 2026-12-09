pub use crate::service::device_discovery_service::DeviceDiscoveryServiceParameters;

/// CCSDS 854.0-M-1 - 3.2.2 DEVICE_DISCOVERY.request
pub struct DeviceDiscoveryRequest<Parameters: DeviceDiscoveryServiceParameters> {
    pub device_discovery_service_access_point_address: Parameters::DeviceDiscoveryServiceAccessPointAddress,
}
