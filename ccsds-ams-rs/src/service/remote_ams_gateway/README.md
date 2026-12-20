# remote_ams_gateway

Implements the service provider at an AMS RAMS gateway (4.4).

## Submodules

| Name | Description |
| --- | --- |
| [async_remote_ams_gateway](./async_remote_ams_gateway.rs) | Implements `AsyncRemoteAmsGateway`, which calls the `RemoteAmsGateway` and awaits the RAMS network transport and the local module (feature `async`). |
| [remote_ams_gateway](./remote_ams_gateway.rs) | Implements the AMS RAMS gateway service provider (4.4). |
