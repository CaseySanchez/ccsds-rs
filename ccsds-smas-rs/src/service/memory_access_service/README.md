# memory_access_service

Implements the Subnetwork Memory Access Service parameters (3.1), primitives (3.2), and provider and user traits.

## Submodules

| Name | Description |
| --- | --- |
| [primitive](./primitive/) | Implements the Subnetwork Memory Access Service primitives (3.2). |
| [memory_access_service_provider](./memory_access_service_provider.rs) | Defines `MemoryAccessServiceProvider`, which the protocol providing the service implements to accept requests. |
| [memory_access_service_user](./memory_access_service_user.rs) | Defines `MemoryAccessServiceUser`, which the user implements to accept indications. |
