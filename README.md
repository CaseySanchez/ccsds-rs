# ccsds-rs

A workspace of implementations of CCSDS publications.

## Crates

| Name | Description |
| --- | --- |
| [ccsds-ams-rs](./ccsds-ams-rs/) | Implements the [CCSDS 735.1-B-1 Asynchronous Message Service](https://ccsds.org/publications/bluebooks/entry/3149/) standard. |
| [ccsds-aos-rs](./ccsds-aos-rs/) | Implements the [CCSDS 732.0-B-5 AOS Space Data Link Protocol](https://ccsds.org/publications/bluebooks/entry/4547/) standard. |
| [ccsds-bp-rs](./ccsds-bp-rs/) | Implements the [CCSDS 734.2-B-1 Bundle Protocol Specification](https://ccsds.org/publications/bluebooks/entry/3164/) standard. |
| [ccsds-cop1-rs](./ccsds-cop1-rs/) | Implements the [CCSDS 232.1-B-2 Communications Operation Procedure-1](https://ccsds.org/publications/bluebooks/entry/3269/) standard. |
| [ccsds-epp-rs](./ccsds-epp-rs/) | Implements the [CCSDS 133.1-B-3 Encapsulation Packet Protocol](https://ccsds.org/publications/bluebooks/entry/3261/) standard. |
| [ccsds-io-rs](./ccsds-io-rs/) | Defines the sender and receiver traits shared by the CCSDS service implementations. |
| [ccsds-ltp-rs](./ccsds-ltp-rs/) | Implements the [CCSDS 734.1-B-1 Licklider Transmission Protocol](https://ccsds.org/publications/bluebooks/entry/3163/) standard. |
| [ccsds-sabr-rs](./ccsds-sabr-rs/) | Implements the [CCSDS 734.3-B-1 Schedule-Aware Bundle Routing](https://ccsds.org/publications/bluebooks/entry/3167/) standard. |
| [ccsds-sdds-rs](./ccsds-sdds-rs/) | Implements the [CCSDS 854.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Device Discovery Service](https://ccsds.org/publications/magentabooks/entry/3299/) standard. |
| [ccsds-sdls-rs](./ccsds-sdls-rs/) | Implements the [CCSDS 355.0-B-2 Space Data Link Security Protocol](https://ccsds.org/publications/bluebooks/entry/3258/) and [CCSDS 355.1-B-1 Space Data Link Security Protocol - Extended Procedures](https://ccsds.org/publications/bluebooks/) standards. |
| [ccsds-skm-rs](./ccsds-skm-rs/) | Implements the [CCSDS 354.0-M-1 Symmetric Key Management](https://ccsds.org/publications/magentabooks/entry/3142/) standard. |
| [ccsds-smas-rs](./ccsds-smas-rs/) | Implements the [CCSDS 852.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Memory Access Service](https://ccsds.org/publications/magentabooks/entry/3297/) standard. |
| [ccsds-spp-rs](./ccsds-spp-rs/) | Implements the [CCSDS 133.0-B-2 Space Packet Protocol](https://ccsds.org/publications/bluebooks/entry/3264/) standard. |
| [ccsds-sps-rs](./ccsds-sps-rs/) | Implements the [CCSDS 851.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Packet Service](https://ccsds.org/publications/magentabooks/entry/3296/) standard. |
| [ccsds-sss-rs](./ccsds-sss-rs/) | Implements the [CCSDS 853.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Synchronisation Service](https://ccsds.org/publications/magentabooks/entry/3298/) standard. |
| [ccsds-sts-rs](./ccsds-sts-rs/) | Implements the [CCSDS 855.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Test Service](https://ccsds.org/publications/magentabooks/entry/3300/) standard. |
| [ccsds-tc-rs](./ccsds-tc-rs/) | Implements the [CCSDS 232.0-B-4 TC Space Data Link Protocol](https://ccsds.org/publications/bluebooks/entry/3279/) standard. |
| [ccsds-time-code-rs](./ccsds-time-code-rs/) | Implements the [CCSDS 301.0-B-4 Time Code Formats](https://ccsds.org/publications/bluebooks/entry/3147/) standard. |
| [ccsds-tm-rs](./ccsds-tm-rs/) | Implements the [CCSDS 132.0-B-3 TM Space Data Link Protocol](https://ccsds.org/publications/bluebooks/entry/3274/) standard. |
| [ccsds-uslp-rs](./ccsds-uslp-rs/) | Implements the [CCSDS 732.1-B-3 Unified Space Data Link Protocol](https://ccsds.org/publications/bluebooks/entry/3287/) standard. |

## Conventions

- `#![no_std]` with no heap allocation; buffers are supplied by the caller.
- Each specification is implemented verbatim.
- Each service provider exchanges data units through the `Sender` and `Receiver` traits of `ccsds-io-rs`.
