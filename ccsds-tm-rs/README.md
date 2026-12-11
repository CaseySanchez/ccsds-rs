# ccsds-tm-rs

Implements the [CCSDS 132.0-B-3 TM Space Data Link Protocol](https://ccsds.org/publications/bluebooks/entry/3274/) standard.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the protocol procedures at the sending end (4.2) and the receiving end (4.3), and the managed parameters (5). |
| [service](./src/service/) | Implements the service primitives (3.3 through 3.10) and the service providers at the sending end (4.2) and the receiving end (4.3). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the TM Transfer Frame (4.1). |
| [service_data_unit](./src/service_data_unit/) | Implements the Packet, VCA_SDU, FSH_SDU, and OCF_SDU (3.2). |
