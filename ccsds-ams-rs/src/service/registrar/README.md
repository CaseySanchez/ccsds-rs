# registrar

Implements the service provider at an AMS registrar (4.2).

## Submodules

| Name | Description |
| --- | --- |
| [async_registrar](./async_registrar.rs) | Implements `AsyncRegistrar`, which calls the `Registrar` and awaits the transport service, the user, and the clock (feature `async`). |
| [registrar](./registrar.rs) | Implements the AMS registrar service provider (4.2). |
