# packet_service

Implements the Subnetwork Packet Service parameters (3.1), whose types `PacketServiceParameters` defines, primitives (3.2), and provider and user traits.

## Submodules

| Name | Description |
| --- | --- |
| [packet_send_request](./packet_send_request.rs) | Implements the PACKET_SEND.request primitive (3.2.2). |
| [packet_receive_indication](./packet_receive_indication.rs) | Implements the PACKET_RECEIVE.indication primitive (3.2.3). |
| [packet_failure_indication](./packet_failure_indication.rs) | Implements the PACKET_FAILURE.indication primitive (3.2.4). |
| [packet_service_provider](./packet_service_provider.rs) | Defines `PacketServiceProvider`, which the protocol providing the service implements to accept requests. |
| [packet_service_user](./packet_service_user.rs) | Defines `PacketServiceUser`, which the user implements to accept indications. |
