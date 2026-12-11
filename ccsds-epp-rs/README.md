# ccsds-epp-rs

Implements the [CCSDS 133.1-B-3 Encapsulation Packet Protocol](https://ccsds.org/publications/bluebooks/entry/3261/) standard.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the Encapsulation and De-encapsulation functions (4.2, 4.3) and the service access point (2.3). |
| [service](./src/service/) | Implements the ENCAPSULATION.request and ENCAPSULATION.indication primitives (3.3) and the service providers at the sending end (4.2) and the receiving end (4.3). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the Encapsulation Packet (4.1). |
| [service_data_unit](./src/service_data_unit/) | Implements the Data Unit (3.2.1). |
