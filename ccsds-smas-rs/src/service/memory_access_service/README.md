# memory_access_service

Implements the Subnetwork Memory Access Service parameters (3.1), primitives (3.2), and provider and user traits.

## Submodules

| Name | Description |
| --- | --- |
| [read_request](./read_request.rs) | Implements the READ.request primitive (3.2.2). |
| [read_indication](./read_indication.rs) | Implements the READ.indication primitive (3.2.3). |
| [write_request](./write_request.rs) | Implements the WRITE.request primitive (3.2.4). |
| [read_modify_write_request](./read_modify_write_request.rs) | Implements the READ/MODIFY/WRITE.request primitive (3.2.5) and its memory modification (3.2.5.4). |
| [memory_access_result_indication](./memory_access_result_indication.rs) | Implements the MEMORY_ACCESS_RESULT.indication primitive (3.2.6). |
| [memory_access_service_provider](./memory_access_service_provider.rs) | Defines `MemoryAccessServiceProvider`, which the protocol providing the service implements to accept requests. |
| [memory_access_service_user](./memory_access_service_user.rs) | Defines `MemoryAccessServiceUser`, which the user implements to accept indications. |
