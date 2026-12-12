# ccsds-ltp-rs

Implements the [CCSDS 734.1-B-1 Licklider Transmission Protocol](https://ccsds.org/publications/bluebooks/entry/3163/) standard.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the LTP management information base (annex C). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the LTP segment structure (RFC 5326 3) and self-delimiting numeric values (RFC 5326 2). |
| [service](./src/service/) | Implements the LTP service primitives (4). |
