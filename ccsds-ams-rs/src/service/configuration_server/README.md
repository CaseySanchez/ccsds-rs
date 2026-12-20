# configuration_server

Implements the service provider at an AMS configuration server (4.2).

## Submodules

| Name | Description |
| --- | --- |
| [async_configuration_server](./async_configuration_server.rs) | Implements `AsyncConfigurationServer`, which calls the `ConfigurationServer` and awaits the transport service, the user, and the clock (feature `async`). |
| [configuration_server](./configuration_server.rs) | Implements the AMS configuration server service provider (4.2). |
