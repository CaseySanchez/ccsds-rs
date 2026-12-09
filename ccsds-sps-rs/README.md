# ccsds-sps-rs

Implements the [CCSDS 851.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Packet Service](https://ccsds.org/publications/magentabooks/entry/3296/) standard.

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the PACKET_SEND.request, PACKET_RECEIVE.indication, and PACKET_FAILURE.indication primitives (3.2) and the Subnetwork Packet Service provider. |
| [service_data_unit](./src/service_data_unit/) | Implements the Data parameter (3.1.2). |
