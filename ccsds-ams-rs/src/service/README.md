# service

Implements the Asynchronous Message Service primitives, the module, registrar, configuration server, and RAMS gateway service providers, and the transport service primitives.

## Submodules

| Name | Description |
| --- | --- |
| [asynchronous_message_service](./asynchronous_message_service/) | Implements the AMS service primitives (3.1). |
| [module](./module/) | Implements the service provider at an AMS module (4.2, 4.3). |
| [registrar](./registrar/) | Implements the service provider at an AMS registrar (4.2). |
| [configuration_server](./configuration_server/) | Implements the service provider at an AMS configuration server (4.2). |
| [remote_ams_gateway](./remote_ams_gateway/) | Implements the service provider at an AMS RAMS gateway (4.4). |
| [transport_service](./transport_service.rs) | Implements the TRANSPORT.request and TRANSPORT.indication primitives (3.2). |
