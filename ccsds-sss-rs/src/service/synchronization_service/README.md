# synchronization_service

Implements the Subnetwork Synchronisation Service parameters (3.1), primitives (3.2), and provider and user traits.

## Submodules

| Name | Description |
| --- | --- |
| [primitive](./primitive/) | Implements the Subnetwork Synchronisation Service primitives (3.2). |
| [event_subscriptions](./event_subscriptions.rs) | Records the event subscriptions that EVENT.request starts and stops (3.2.4.4) and issues EVENT.indication to each subscriber. |
| [synchronization_service_provider](./synchronization_service_provider.rs) | Defines `SynchronizationServiceProvider`, which the protocol providing the service implements to accept requests. |
| [synchronization_service_user](./synchronization_service_user.rs) | Defines `SynchronizationServiceUser`, which the user implements to accept indications. |
