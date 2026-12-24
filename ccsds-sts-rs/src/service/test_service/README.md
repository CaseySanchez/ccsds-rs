# test_service

Implements the Subnetwork Test Service parameters (3.1), primitives (3.2), and provider and user traits.

## Submodules

| Name | Description |
| --- | --- |
| [test_request](./test_request.rs) | Implements the TEST.request primitive (3.2.2). |
| [test_indication](./test_indication.rs) | Implements the TEST.indication primitive (3.2.3). |
| [test_service_provider](./test_service_provider.rs) | Defines `TestServiceProvider`, which the protocol providing the service implements to accept requests. |
| [test_service_user](./test_service_user.rs) | Defines `TestServiceUser`, which the user implements to accept indications. |
