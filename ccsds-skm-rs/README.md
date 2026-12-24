# ccsds-skm-rs

Implements the [CCSDS 354.0-M-1 Symmetric Key Management](https://ccsds.org/publications/magentabooks/entry/3142/) standard.

## Dependencies

None. CCSDS 354.0-M-1 contains no normative references (1.8).

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the messages exchanged by the key management service procedures (4.3). |
| [function](./src/function/) | Implements the key types and key lifecycle (3), the key management service procedures (4.3), and the managed parameters (4.1). |

## Examples

The Initiator and the Recipient each hold a `KeyStore`, which performs no I/O. Each procedure returns the message that the document defines, for the caller to transfer to the other end, where the matching method takes it. The caller supplies the key buffers and, for the procedures that need it, an implementation of `Cryptography`.

| Name | Description |
| --- | --- |
| [activating_and_deactivating_a_session_key](./examples/activating_and_deactivating_a_session_key.rs) | Activates a session key at the Initiator and the Recipient through a Key Activation message, reads it through `KeyStore::key`, and deactivates it through a Key Deactivation message. |

```sh
cargo run -p ccsds-skm-rs --example activating_and_deactivating_a_session_key
```

Each example prints the messages it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
