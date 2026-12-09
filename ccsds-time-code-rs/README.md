# ccsds-time-code-rs

Implements the [CCSDS 301.0-B-4 Time Code Formats](https://ccsds.org/publications/bluebooks/entry/3147/) standard.

## Modules

| Name | Description |
| --- | --- |
| [time_code_field](./src/time_code_field/) | Implements the Time Code Fields (3.1). |
| [ccsds_unsegmented_time_code](./src/ccsds_unsegmented_time_code/) | Implements the CCSDS Unsegmented Time Code (CUC) (3.2). |
| [ccsds_day_segmented_time_code](./src/ccsds_day_segmented_time_code/) | Implements the CCSDS Day Segmented Time Code (CDS) (3.3). |
| [ccsds_calendar_segmented_time_code](./src/ccsds_calendar_segmented_time_code/) | Implements the CCSDS Calendar Segmented Time Code (CCS) (3.4). |
| [ccsds_ascii_calendar_segmented_time_code](./src/ccsds_ascii_calendar_segmented_time_code/) | Implements the CCSDS ASCII Calendar Segmented Time Code (ASCII) (3.5). |
| [agency_defined_time_code](./src/agency_defined_time_code/) | Implements the Agency-Defined Codes (3.6). |
| [range_of_segment_counters](./src/range_of_segment_counters/) | Implements the Range of Segment Counters for Segmented Time Codes (Annex A). |
