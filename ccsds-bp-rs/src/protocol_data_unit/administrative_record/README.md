# administrative_record

Implements administrative records (RFC 5050 6.1), bundle status reports (RFC 5050 6.1.1), custody signals (RFC 5050 6.1.2), and the aggregate custody signal (CCSDS 734.2-B-1 D3.2).

## Submodules

| Name | Description |
| --- | --- |
| [administrative_record](./administrative_record.rs) | Encodes and decodes an administrative record of any record type. |
| [aggregate_custody_signal](./aggregate_custody_signal.rs) | Encodes, decodes, and validates an aggregate custody signal. |
| [bundle_status_report](./bundle_status_report.rs) | Encodes, decodes, and validates a bundle status report. |
| [custody_signal](./custody_signal.rs) | Encodes, decodes, and validates a custody signal. |
| [delay_tolerant_networking_time](./delay_tolerant_networking_time.rs) | DTN time comprising seconds since the start of the year 2000 and nanoseconds. |
| [fill](./fill.rs) | Contiguous sequence of custody IDs. |
| [fills](./fills.rs) | Sequence of fills of an aggregate custody signal. |
