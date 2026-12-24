# ccsds-sdls-rs

Implements the [CCSDS 355.0-B-2 Space Data Link Security Protocol](https://ccsds.org/publications/bluebooks/entry/3258/) and [CCSDS 355.1-B-1 Space Data Link Security Protocol - Extended Procedures](https://ccsds.org/publications/bluebooks/) standards.

## Dependencies

Each crate below implements a document that CCSDS 355.1-B-1 references normatively (1.8 References).

| Crate | Reference |
| --- | --- |
| [ccsds-skm-rs](../ccsds-skm-rs/) | [2] CCSDS 354.0-R-1 Symmetric Key Management |

Reference [2] cites CCSDS 354.0-R-1; `ccsds-skm-rs` implements CCSDS 354.0-M-1.

CCSDS 355.0-B-2 references CCSDS 355.1-B-1 normatively (1.8 [6]), and CCSDS 355.1-B-1 references CCSDS 355.0-B-1 (1.8 [1]); this crate implements both.

CCSDS 355.0-B-2 also references CCSDS 132.0-B-3, 232.0-B-4, 732.0-B-4, and 732.1-B-2 (1.8 [1], [2], [3], [5]). Those crates depend on this crate instead.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the ApplySecurity (3.2, 4.2.3) and ProcessSecurity (3.3, 4.2.4) functions, the caller-supplied cryptographic function interface, and the Extended Procedures Initiator and Recipient (355.1-B-1 3). |
| [service](./src/service/) | Implements the Security Association Management Service parameters (3.4), the Security Association data base (4.2.2), and the Extended Procedures service PDU data fields (355.1-B-1 5.4, 5.5, 5.6). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the Security Header (4.1.1), Security Trailer (4.1.2), Extended Procedures PDU (355.1-B-1 5.3.2), and Frame Security Report (355.1-B-1 4.2.2). |

## Examples

The ApplySecurity and ProcessSecurity functions transform a Transfer Frame in place in the caller's buffer and perform no I/O. The caller supplies the Security Association data base, the key store of [ccsds-skm-rs](../ccsds-skm-rs/), and an implementation of `CryptographicFunction`.

The checksum in the example stands in for a message authentication code algorithm so that the example is self-contained. It provides no security. Implement `CryptographicFunction` with a vetted cryptographic library.

| Name | Description |
| --- | --- |
| [authenticating_a_transfer_frame](./examples/authenticating_a_transfer_frame.rs) | Authenticates a Transfer Frame with the ApplySecurity function, verifies it with the ProcessSecurity function, and rejects a replayed Transfer Frame. |

```sh
cargo run -p ccsds-sdls-rs --example authenticating_a_transfer_frame
```

Each example prints the data units it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
