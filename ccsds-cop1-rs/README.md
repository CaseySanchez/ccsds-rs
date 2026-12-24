# ccsds-cop1-rs

Implements the [CCSDS 232.1-B-2 Communications Operation Procedure-1](https://ccsds.org/publications/bluebooks/entry/3269/) standard.

## Dependencies

None. CCSDS 232.1-B-2 references CCSDS 232.0-B-2 and 732.1-B-1 normatively (1.7 [3], [4]). Those crates depend on this crate instead; this crate exchanges the inter-procedure signals of section 3 as plain values.

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the FOP-1 and FARM-1 interface signals (3) and the COP-1 directives and notifications (4). |
| [function](./src/function/) | Implements FOP-1 (5), FARM-1 (6), and the managed parameters (7). |

## Examples

FOP-1 and FARM-1 are sans-I/O state machines. The caller passes each event to FOP-1 through `operate`, then calls `output` until it returns `None` to obtain the notifications for the Higher Procedures and the requests for the Lower Procedures. For the Expedited Service, `operate` itself returns the Type-BD frame to transmit after those outputs. FARM-1 returns each accepted Frame Data Unit. The caller implements `Timer` and supplies the Wait_Queue and Sent_Queue storage.

| Name | Description |
| --- | --- |
| [transferring_a_frame_data_unit_with_the_sequence_controlled_service](./examples/transferring_a_frame_data_unit_with_the_sequence_controlled_service.rs) | Initiates the AD Service, transfers a Frame Data Unit with the Sequence-Controlled Service from FOP-1 to FARM-1, and confirms it through the CLCW reported by FARM-1. |

```sh
cargo run -p ccsds-cop1-rs --example transferring_a_frame_data_unit_with_the_sequence_controlled_service
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
