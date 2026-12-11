# ccsds-spp-rs

Implements the [CCSDS 133.0-B-2 Space Packet Protocol](https://ccsds.org/publications/bluebooks/entry/3264/) standard.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the Packet Assembly, Packet Transfer, Packet Reception, and Packet Extraction functions (4.2, 4.3). |
| [service](./src/service/) | Implements the Packet Service (3.3) and Octet String Service (3.4) primitives and the sending end and receiving end service providers. |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the Space Packet (4.1). |
| [service_data_unit](./src/service_data_unit/) | Implements the Octet String (3.2.3). |
