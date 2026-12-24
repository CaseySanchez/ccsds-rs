# ccsds-smas-rs

Implements the [CCSDS 852.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Memory Access Service](https://ccsds.org/publications/magentabooks/entry/3297/) standard.

## Dependencies

None. CCSDS 852.0-M-1 contains no normative references (1.7).

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the READ.request, READ.indication, WRITE.request, READ/MODIFY/WRITE.request, and MEMORY_ACCESS_RESULT.indication primitives (3.2) and the provider and user traits of the Subnetwork Memory Access Service. |
| [service_data_unit](./src/service_data_unit/) | Implements the Data (3.1.9) and Mask (3.1.8) parameters. |

## Examples

The service is a pair of traits. The protocol providing the service implements `MemoryAccessServiceProvider`, and the user implements `MemoryAccessServiceUser`. `ReadModifyWriteRequest::modify` applies the Mask and Data to the memory (3.2.5.4). The caller defines the type of each service parameter that the document leaves to the implementation.

| Name | Description |
| --- | --- |
| [writing_modifying_and_reading_memory](./examples/writing_modifying_and_reading_memory.rs) | Implements `MemoryAccessServiceProvider` with a subnetwork holding the memory at the destination, which serves a WRITE.request and a READ/MODIFY/WRITE.request with MEMORY_ACCESS_RESULT.indication acknowledgments and a READ.request with a READ.indication, and rejects an access beyond the memory. |

```sh
cargo run -p ccsds-smas-rs --example writing_modifying_and_reading_memory
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
