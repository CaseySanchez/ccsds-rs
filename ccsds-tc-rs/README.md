# ccsds-tc-rs

Implements the [CCSDS 232.0-B-4 TC Space Data Link Protocol](https://ccsds.org/publications/bluebooks/entry/3279/) standard.

## Modules

| Name | Description |
| --- | --- |
| [function](./src/function/) | Implements the protocol procedures at the sending end (4.3) and the receiving end (4.4), and the managed parameters (5). |
| [service](./src/service/) | Implements the service primitives (3.3 through 3.9) and the service providers at the sending end (4.3) and the receiving end (4.4). |
| [protocol_data_unit](./src/protocol_data_unit/) | Implements the TC Transfer Frame (4.1.1) and the Communications Link Control Word (4.2.1). |
| [service_data_unit](./src/service_data_unit/) | Implements the Packet, MAP_SDU, and VCA_SDU (3.2). |

## Conventions

- Poll each future returned by `SendingEnd` to completion. Dropping a future between the transmission of a Transfer Frame and its accept or reject response leaves FOP-1 waiting for that response.
