# device_discovery_service

Implements the Subnetwork Device Discovery Service parameters (3.1), primitives (3.2), and provider and user traits.

## Submodules

| Name | Description |
| --- | --- |
| [primitive](./primitive/) | Implements the Subnetwork Device Discovery Service primitives (3.2). |
| [device_discovery_service_provider](./device_discovery_service_provider.rs) | Defines `DeviceDiscoveryServiceProvider`, which the protocol providing the service implements to accept requests. |
| [device_discovery_service_user](./device_discovery_service_user.rs) | Defines `DeviceDiscoveryServiceUser`, which the user implements to accept indications. |
