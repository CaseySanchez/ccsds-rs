//! Implements the Device Discovery Service traits with a subnetwork that issues a DEVICE_DISCOVERY.indication per device found and a DEVICE_DISCOVERY_LOSS.indication when a device is lost.

use ccsds_sdds_rs::service::device_discovery_service::DeviceDiscoveryServiceParameters;
use ccsds_sdds_rs::service::device_discovery_service::device_discovery_service_provider::DeviceDiscoveryServiceProvider;
use ccsds_sdds_rs::service::device_discovery_service::device_discovery_service_user::DeviceDiscoveryServiceUser;
use ccsds_sdds_rs::service::device_discovery_service::primitive::device_discovery_indication::DeviceDiscoveryIndication;
use ccsds_sdds_rs::service::device_discovery_service::primitive::device_discovery_loss_indication::DeviceDiscoveryLossIndication;
use ccsds_sdds_rs::service::device_discovery_service::primitive::device_discovery_request::DeviceDiscoveryRequest;

const DEVICE_DISCOVERY_SERVICE_ACCESS_POINT_ADDRESS: u8 = 0x01;
const DEVICE_ADDRESSES: [u16; 2] = [0x0010, 0x0020];

// The caller defines the type of each service parameter that the document leaves to the implementation.
struct Parameters;

impl DeviceDiscoveryServiceParameters for Parameters {
    type DeviceDiscoveryServiceAccessPointAddress = u8;
    type DeviceAddress = u16;
    type DeviceMetadata = u32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UserError {
    NoDeviceDiscovered,
}

struct User {
    discovered: usize,
}

impl DeviceDiscoveryServiceUser<Parameters> for User {
    type Error = UserError;

    // DEVICE_DISCOVERY.indication
    fn device_discovery_indication(&mut self, device_discovery_indication: DeviceDiscoveryIndication<Parameters>) -> Result<(), Self::Error> {
        println!("discovering_devices: DEVICE_DISCOVERY.indication address {:#04X}, Device Address {:#06X}, Device Metadata {:?}", device_discovery_indication.device_discovery_service_access_point_address, device_discovery_indication.device_address, device_discovery_indication.device_metadata);

        self.discovered += 1;

        Ok(())
    }

    // DEVICE_DISCOVERY_LOSS.indication
    fn device_discovery_loss_indication(&mut self, device_discovery_loss_indication: DeviceDiscoveryLossIndication<Parameters>) -> Result<(), Self::Error> {
        println!("discovering_devices: DEVICE_DISCOVERY_LOSS.indication address {:#04X}, Device Address {:#06X}, Device Metadata {:?}", device_discovery_loss_indication.device_discovery_service_access_point_address, device_discovery_loss_indication.device_address, device_discovery_loss_indication.device_metadata);

        self.discovered = match self.discovered.checked_sub(1) {
            Some(discovered) => discovered,
            None => return Err(UserError::NoDeviceDiscovered),
        };

        Ok(())
    }
}

// The protocol providing the service searches the subnetwork and issues one DEVICE_DISCOVERY.indication per device found.
struct Subnetwork<'u> {
    device_addresses: [u16; 2],
    user: &'u mut User,
}

impl Subnetwork<'_> {
    // Issue DEVICE_DISCOVERY_LOSS.indication when a discovered device stops responding.
    fn lose_device(&mut self, device_address: u16) -> Result<(), UserError> {
        let device_discovery_loss_indication = DeviceDiscoveryLossIndication { device_discovery_service_access_point_address: DEVICE_DISCOVERY_SERVICE_ACCESS_POINT_ADDRESS, device_address, device_metadata: None };

        self.user.device_discovery_loss_indication(device_discovery_loss_indication)
    }
}

impl DeviceDiscoveryServiceProvider<Parameters> for Subnetwork<'_> {
    type Error = UserError;

    // DEVICE_DISCOVERY.request
    fn device_discovery_request(&mut self, device_discovery_request: &DeviceDiscoveryRequest<Parameters>) -> Result<(), Self::Error> {
        for device_address in self.device_addresses {
            let device_discovery_indication = DeviceDiscoveryIndication {
                device_discovery_service_access_point_address: device_discovery_request.device_discovery_service_access_point_address,
                device_address,
                device_metadata: None,
            };

            if let Err(user_error) = self.user.device_discovery_indication(device_discovery_indication) {
                return Err(user_error);
            }
        }

        Ok(())
    }
}

fn run() -> Result<(), &'static str> {
    let mut user = User { discovered: 0 };
    let mut subnetwork = Subnetwork { device_addresses: DEVICE_ADDRESSES, user: &mut user };

    // DEVICE_DISCOVERY.request
    if subnetwork.device_discovery_request(&DeviceDiscoveryRequest { device_discovery_service_access_point_address: DEVICE_DISCOVERY_SERVICE_ACCESS_POINT_ADDRESS }).is_err() {
        return Err("device discovery request failed");
    }

    if subnetwork.user.discovered != DEVICE_ADDRESSES.len() {
        return Err("unexpected number of discovered devices");
    }

    if subnetwork.lose_device(DEVICE_ADDRESSES[1]).is_err() {
        return Err("device discovery loss indication failed");
    }

    if user.discovered != 1 {
        return Err("unexpected number of discovered devices after loss");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("discovering_devices: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("discovering_devices: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
