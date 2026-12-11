# ccsds-cop1-rs

Implements the [CCSDS 232.1-B-2 Communications Operation Procedure-1](https://ccsds.org/publications/bluebooks/entry/3269/) standard.

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the FOP-1 and FARM-1 interface signals (3) and the COP-1 directives and notifications (4). |
| [function](./src/function/) | Implements FOP-1 (5), FARM-1 (6), and the managed parameters (7). |
