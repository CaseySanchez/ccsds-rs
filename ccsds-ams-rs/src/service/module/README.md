# module

Implements the service provider at an AMS module (4.3).

## Submodules

| Name | Description |
| --- | --- |
| [async_module](./async_module.rs) | Implements `AsyncModule`, which calls the `Module` and awaits the transport services, the user, and the clock (feature `async`). |
| [module](./module.rs) | Implements the AMS module service provider (4.3). |
