# ccsds-uslp-rs

Implements the [CCSDS 732.1-B-3 Unified Space Data Link Protocol](https://ccsds.org/publications/bluebooks/entry/3287/) standard.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the protocol procedures at the sending end (4.2) and the receiving end (4.3), and the managed parameters (5). |
| [service](./src/service/) | Implements the service primitives (3.3 through 3.12) and the service providers at the sending end (4.2) and the receiving end (4.3). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the protocol data units of the Unified Space Data Link Protocol (4.1, D1). |
| [service_data_unit](./src/service_data_unit/) | Implements the service data units (3.2). |
