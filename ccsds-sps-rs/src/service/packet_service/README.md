# packet_service

Implements the Subnetwork Packet Service parameters (3.1), primitives (3.2), and provider and user traits.

## Submodules

| Name | Description |
| --- | --- |
| [primitive](./primitive/) | Implements the Subnetwork Packet Service primitives (3.2). |
| [packet_service_provider](./packet_service_provider.rs) | Defines `PacketServiceProvider`, which the protocol providing the service implements to accept requests. |
| [packet_service_user](./packet_service_user.rs) | Defines `PacketServiceUser`, which the user implements to accept indications. |
