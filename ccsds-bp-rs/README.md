# ccsds-bp-rs

Implements the [CCSDS 734.2-B-1 Bundle Protocol Specification](https://ccsds.org/publications/bluebooks/entry/3164/) standard.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the bundle protocol agent procedures (RFC 5050 5, 6) Compressed Bundle Header Encoding (RFC 6260 3), and the DTPC procedures (annex E). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the bundle format (RFC 5050 4), administrative records (RFC 5050 6.1), the "ipn" scheme (RFC 6260 2.1), the ECOS, ACS, and CTEB formats (annexes C, D), and the DTPC PDU (annex E). |
| [service](./src/service/) | Implements the BP service primitives (CCSDS 734.2-B-1 4), the bundle protocol agent service provider (RFC 5050 5), the LTP and Encapsulation Service convergence layer adapters (annex B), and the DTPC service and entity (annex E). |
