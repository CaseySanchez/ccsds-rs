# ccsds-smas-rs

Implements the [CCSDS 852.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Memory Access Service](https://ccsds.org/publications/magentabooks/entry/3297/) standard.

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the READ.request, READ.indication, WRITE.request, READ/MODIFY/WRITE.request, and MEMORY_ACCESS_RESULT.indication primitives (3.2) and the Subnetwork Memory Access Service provider. |
| [service_data_unit](./src/service_data_unit/) | Implements the Data (3.1.9) and Mask (3.1.8) parameters. |
