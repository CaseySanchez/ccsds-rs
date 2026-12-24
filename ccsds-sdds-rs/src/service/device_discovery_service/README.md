# device_discovery_service

Implements the Subnetwork Device Discovery Service parameters (3.1), primitives (3.2), and provider and user traits.

## Submodules

| Name | Description |
| --- | --- |
| [device_discovery_request](./device_discovery_request.rs) | Implements the DEVICE_DISCOVERY.request primitive (3.2.2). |
| [device_discovery_indication](./device_discovery_indication.rs) | Implements the DEVICE_DISCOVERY.indication primitive (3.2.3). |
| [device_discovery_loss_indication](./device_discovery_loss_indication.rs) | Implements the DEVICE_DISCOVERY_LOSS.indication primitive (3.2.4). |
| [device_discovery_service_provider](./device_discovery_service_provider.rs) | Defines `DeviceDiscoveryServiceProvider`, which the protocol providing the service implements to accept requests. |
| [device_discovery_service_user](./device_discovery_service_user.rs) | Defines `DeviceDiscoveryServiceUser`, which the user implements to accept indications. |
