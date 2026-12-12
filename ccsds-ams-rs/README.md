# ccsds-ams-rs

Implements the [CCSDS 735.1-B-1 Asynchronous Message Service](https://ccsds.org/publications/bluebooks/entry/3149/) standard.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the Meta-AMS configuration procedures (4.2) and the Application AMS communication procedures (4.3). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the AAMS, MAMS, and RAMS protocol data units (5). |
| [service](./src/service/) | Implements the AMS service primitives (3.1), the module, registrar, and configuration server service providers (4.2, 4.3), and the transport service primitives (3.2). |
