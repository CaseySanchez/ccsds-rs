# ccsds-sdls-rs

Implements the [CCSDS 355.0-B-2 Space Data Link Security Protocol](https://ccsds.org/publications/bluebooks/entry/3258/) and [CCSDS 355.1-B-1 Space Data Link Security Protocol - Extended Procedures](https://ccsds.org/publications/bluebooks/) standards.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the ApplySecurity (3.2, 4.2.3) and ProcessSecurity (3.3, 4.2.4) functions and the caller-supplied cryptographic function interface. |
| [service](./src/service/) | Implements the Security Association Management Service parameters (3.4) and the Security Association data base (4.2.2). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the Security Header (4.1.1) and Security Trailer (4.1.2). |
