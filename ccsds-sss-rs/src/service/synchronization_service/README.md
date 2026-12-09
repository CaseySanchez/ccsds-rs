# synchronization_service

Implements the Subnetwork Synchronisation Service parameters (3.1), primitives (3.2), and provider.

## Submodules

| Name | Description |
| --- | --- |
| [time_request](./time_request.rs) | Implements the TIME.request primitive (3.2.2). |
| [time_indication](./time_indication.rs) | Implements the TIME.indication primitive (3.2.3). |
| [event_request](./event_request.rs) | Implements the EVENT.request primitive (3.2.4). |
| [event_indication](./event_indication.rs) | Implements the EVENT.indication primitive (3.2.5). |
| [synchronization_service_provider](./synchronization_service_provider.rs) | Passes requests to the underlying protocol, holds event subscriptions, and delivers indications by SYNCSAP Address. |
