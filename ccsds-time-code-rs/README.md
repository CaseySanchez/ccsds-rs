# ccsds-time-code-rs

Implements the [CCSDS 301.0-B-4 Time Code Formats](https://ccsds.org/publications/bluebooks/entry/3147/) standard.

## Dependencies

None. CCSDS 301.0-B-4 contains no normative references.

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

## Examples

Binary time codes are read-only and mutable views over caller-supplied buffers. `new` checks only the buffer length, and `validate` checks the field values that the document constrains. Subfield accessors return views. ASCII time codes are values with `decode` and `encode`.

The length of the time specification field (T-field) follows from the time code preamble field (P-field), so write the P-field before the view of the whole time code is constructed.

| Name | Description |
| --- | --- |
| [writing_a_ccsds_unsegmented_time_code](./examples/writing_a_ccsds_unsegmented_time_code.rs) | Writes the P-field through `TimeCodePreambleFieldMut`, then the basic and fractional time units through `CcsdsUnsegmentedTimeCodeMut`. |
| [reading_a_ccsds_unsegmented_time_code](./examples/reading_a_ccsds_unsegmented_time_code.rs) | Reads the P-field and the basic and fractional time units through `CcsdsUnsegmentedTimeCode`. |
| [writing_a_ccsds_day_segmented_time_code](./examples/writing_a_ccsds_day_segmented_time_code.rs) | Writes the P-field through `TimeCodePreambleFieldMut`, then the day and millisecond of day through `CcsdsDaySegmentedTimeCodeMut`, and validates the result. |
| [encoding_and_decoding_an_ascii_time_code](./examples/encoding_and_decoding_an_ascii_time_code.rs) | Encodes an `AsciiTimeCodeA` into a caller-supplied buffer and decodes it back. |

```sh
cargo run -p ccsds-time-code-rs --example writing_a_ccsds_unsegmented_time_code
cargo run -p ccsds-time-code-rs --example reading_a_ccsds_unsegmented_time_code
cargo run -p ccsds-time-code-rs --example writing_a_ccsds_day_segmented_time_code
cargo run -p ccsds-time-code-rs --example encoding_and_decoding_an_ascii_time_code
```

Each example prints the time code it produces and exits with `PASSED`, or with `FAILED` and a nonzero status.
