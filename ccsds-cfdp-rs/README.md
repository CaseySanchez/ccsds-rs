# ccsds-cfdp-rs

Implements the [CCSDS 727.0-B-5 CCSDS File Delivery Protocol (CFDP)](https://ccsds.org/searchpubs/entry/3151/) standard.

## Dependencies

| Crate | Reason |
| --- | --- |
| [ccsds-tc-rs](../ccsds-tc-rs/) | The PDU CRC is the Frame Error Control Field procedure of CCSDS 232.0-B (4.1.1, reference [4]). |

CCSDS 727.0-B-5 also references the candidate Unitdata Transfer (UT) layers normatively (1.6 [1], [2], [3], [8], [9]). This crate does not implement a UT layer; the caller carries each PDU as a UT_SDU over the underlying service.

The `async` feature also depends on [ccsds-io-rs](../ccsds-io-rs/), which no document references.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the core procedures (4), the user operations (6), the management information base (8), and the Store and Forward Overlay (annex B). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the PDU formats (5) and the Reserved CFDP Messages (6, annex B). |
| [service](./src/service/) | Implements the CFDP service primitives (3.4), the UT service primitives (3.3), and the CFDP entity. |

## Conventions

Entity:

- One `Entity` both sends and receives. Each method accepts one input and returns the `EntityOutputs` it causes. Poll them until they return `None`.
- The `Entity` never accesses files. It returns each `VirtualFilestoreRequest` as an output, and the caller passes the `VirtualFilestoreResult` back to `Entity::virtual_filestore_result`. Writing, retaining, and discarding a received file have no result.
- Call `Entity::expire_timers` at `Entity::next_expiration`, or periodically. Timers are evaluated against the caller-supplied `Clock` only when it is called.
- Every fault declared is also returned as a `FaultLogEntry` (4.8.3).
- A PDU whose CRC or destination entity ID does not match is discarded silently. A PDU that does not conform to section 5 is discarded and returned as an error.
- `Entity::abandon` ends a transaction without issuing a PDU. The document defines abandonment only as a fault response (4.8.2), and no request primitive for it.
- An empty transaction history pool keeps no history, so a PDU that arrives after its transaction closed starts a new transaction.
- An ignored checksum failure ends the transaction with condition code 'File checksum failure' and delivery code 'Data Incomplete'.

User operations and the Store and Forward Overlay:

- Each operation turns the primitives it is passed into the `PutRequest`s the document requires, for the caller to submit to the `Entity`. It never calls the `Entity`.
- An indication borrows from the `Entity`. To answer one, copy `MessagesToUser::buffer()`, and rebuild the messages from the copy with `MessagesToUser::new`.
- Proxy Segmentation Control follows table 6-10 as printed, whose values are the inverse of table 5-1.
- The caller computes the route of an overlay transmission (B2.3) and passes the next waypoint.
- The final waypoint sends the file under the source file name of the SFO Request (B2.5.10), although it stored the file under another name. The caller's filestore maps one to the other.

## Conformance

The items of annex A that the crate does not implement:

| Item | Status | Description |
| --- | --- | --- |
| CFDP-1S-26, CFDP-1R-24, CFDP-2S-35, CFDP-2R-34 | Optional | Checksum types 1 to 3 (4.2.2.5). A preferred type that is not available is replaced as 4.2.2.8 states. |
| Routing procedures of the Store and Forward Overlay (e.g., SFOS-09) | Mandatory for the overlay | Routing (B2.3) is left to the caller. |

## Features

| Name | Description |
| --- | --- |
| `async` | Adds `AsyncEntity`, which calls the `Entity` and awaits the UT layer, the virtual filestore, the user, and the clock through the `ccsds-io-rs` traits. |

With `async`:

- The UT layer implements `Deliver<UnitdataRequest<'a, Address>>` and `Receive` with `Item<'b> = UnitdataIndication<'b, Address>`.
- The virtual filestore implements `Deliver<VirtualFilestoreRequest<'a>>` and `Receive` with `Item<'b> = VirtualFilestoreResult<'b>`. Its `receive` stays pending while no request awaits a result.
- The user implements `Deliver<Indication<'a>>` and `Deliver<FaultLogEntry>`, and for `run` also `Deliver<EntityError>`.
- The `Entity`'s `Clock` also implements `Alarm<Instant = Duration>`, so the wrapper waits on the same clock the `Entity` reads.
- `AsyncEntity::run` waits for the first of an `EntityInput`, a received PDU, a virtual filestore result, and `Entity::next_expiration`, applies it, delivers every output, and repeats until an I/O error.
- An `EntityError` (e.g., a PDU that does not conform to section 5, a full transaction pool, or a request for an unknown transaction) does not end `run`. It is delivered to the user, and `run` continues unless the user returns an error. The other methods return it. An expiration that fails and stays due is not repeated after 8 failures until another event.
- `run` drops the receptions that did not complete, so no source may lose an item when a `receive` future is dropped before it completes.

## Examples

The `Entity` is sans-I/O. Each method takes a primitive, or a PDU received from the UT layer, and returns the PDUs to send, the virtual filestore requests to perform, and the indications to deliver. The caller implements the management information base, the clock, and the virtual filestore, and supplies every pool and buffer.

| Name | Description |
| --- | --- |
| [transferring_a_file_unreliably](./examples/transferring_a_file_unreliably.rs) | Transfers a file between two entities in unacknowledged mode (class 1). |
| [transferring_a_file_reliably](./examples/transferring_a_file_reliably.rs) | Transfers a file between two entities in acknowledged mode (class 2) and loses one File Data PDU, which the receiving entity requests again with a NAK PDU. |
| [requesting_a_file_by_proxy](./examples/requesting_a_file_by_proxy.rs) | Requests a file from a remote entity with a Proxy Put Request, and receives the file and the Proxy Put Response. |
| [file_udp_tokio](./examples/file_udp_tokio.rs) | Transfers a file between two `AsyncEntity`s, each driven by `run` over a `ccsds-io-rs` `tokio-udp` `UdpLink` on loopback, with a clock over `tokio::time`, on a tokio current-thread runtime (`async` feature). |

```sh
cargo run -p ccsds-cfdp-rs --example transferring_a_file_unreliably
cargo run -p ccsds-cfdp-rs --example transferring_a_file_reliably
cargo run -p ccsds-cfdp-rs --example requesting_a_file_by_proxy
cargo run -p ccsds-cfdp-rs --features async --example file_udp_tokio
```

Each example prints the primitives it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
