pub mod device_discovery_request;
pub mod device_discovery_indication;
pub mod device_discovery_loss_indication;
pub mod device_discovery_service_provider;

use core::convert::Infallible;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceDiscoveryServiceProviderError<SenderError = Infallible, UserError = Infallible> {
    UnmanagedServiceAccessPointAddress,
    SenderError(SenderError),
    UserError(UserError),
}

/// CCSDS 854.0-M-1 - 3.1 Service Parameters
pub trait DeviceDiscoveryServiceParameters {
    /// CCSDS 854.0-M-1 - 3.1.2 Device Discovery Service Access Point Address
    type DeviceDiscoveryServiceAccessPointAddress;

    /// CCSDS 854.0-M-1 - 3.1.3 Device Address
    type DeviceAddress;

    /// CCSDS 854.0-M-1 - 3.1.4 Device Metadata
    type DeviceMetadata;
}

#[cfg(test)]
pub(crate) mod test {
    use crate::service::device_discovery_service::DeviceDiscoveryServiceParameters;

    pub(crate) struct TestParameters;

    impl DeviceDiscoveryServiceParameters for TestParameters {
        type DeviceDiscoveryServiceAccessPointAddress = u8;
        type DeviceAddress = u16;
        type DeviceMetadata = u32;
    }
}
