# ccsds-ltp-rs

Implements the [CCSDS 734.1-B-1 Licklider Transmission Protocol](https://ccsds.org/publications/bluebooks/entry/3163/) standard.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the LTP internal procedures (RFC 5326 6), LTP authentication (RFC 5327 2.1), Service Data Aggregation (7.2), and the management information base (annex C). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the LTP segment structure (RFC 5326 3) and self-delimiting numeric values (RFC 5326 2). |
| [service](./src/service/) | Implements the LTP service primitives (4), the SDA service interface (7.2.2), the underlying communication protocol primitives (RFC 5326 5), and the LTP engine. |
