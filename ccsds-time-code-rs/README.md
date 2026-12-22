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

### Writing a CCSDS Unsegmented Time Code

The length of the time specification field (T-field) follows from the time code preamble field (P-field), so write the P-field before the view of the whole time code is constructed.

```rust
use ccsds_time_code_rs::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code_mut::CcsdsUnsegmentedTimeCodeMut;

// P-field: 1958 January 1 epoch, 4 octets of the basic time unit, 2 octets of the fractional time unit.
let mut buffer = [0u8; 7];

buffer[0] = 0b0001_1110;

let mut ccsds_unsegmented_time_code = match CcsdsUnsegmentedTimeCodeMut::new(&mut buffer) {
    Ok(ccsds_unsegmented_time_code) => ccsds_unsegmented_time_code,
    Err(ccsds_unsegmented_time_code_error) => panic!("invalid CCSDS unsegmented time code: {:?}", ccsds_unsegmented_time_code_error),
};

if let Err(ccsds_unsegmented_time_code_error) = ccsds_unsegmented_time_code.validate() {
    panic!("invalid CCSDS unsegmented time code: {:?}", ccsds_unsegmented_time_code_error);
}

let mut time_specification_field = ccsds_unsegmented_time_code.time_specification_field_mut();

if let Err(time_specification_field_error) = time_specification_field.set_basic_time_unit(0x0102_0304) {
    panic!("invalid basic time unit: {:?}", time_specification_field_error);
}

if let Err(time_specification_field_error) = time_specification_field.set_fractional_time_unit(0x8000) {
    panic!("invalid fractional time unit: {:?}", time_specification_field_error);
}

assert_eq!(buffer, [0x1E, 0x01, 0x02, 0x03, 0x04, 0x80, 0x00]);
```

### Reading a CCSDS Unsegmented Time Code

```rust
use ccsds_time_code_rs::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCode;

let ccsds_unsegmented_time_code = match CcsdsUnsegmentedTimeCode::new(&[0x1E, 0x01, 0x02, 0x03, 0x04, 0x80, 0x00]) {
    Ok(ccsds_unsegmented_time_code) => ccsds_unsegmented_time_code,
    Err(ccsds_unsegmented_time_code_error) => panic!("invalid CCSDS unsegmented time code: {:?}", ccsds_unsegmented_time_code_error),
};

if let Err(ccsds_unsegmented_time_code_error) = ccsds_unsegmented_time_code.validate() {
    panic!("invalid CCSDS unsegmented time code: {:?}", ccsds_unsegmented_time_code_error);
}

let time_specification_field = ccsds_unsegmented_time_code.time_specification_field();

assert_eq!(ccsds_unsegmented_time_code.time_code_preamble_field().basic_time_unit_length(), 4);
assert_eq!(time_specification_field.basic_time_unit(), 0x0102_0304);
assert_eq!(time_specification_field.fractional_time_unit(), 0x8000);
```

### Writing a CCSDS Day Segmented Time Code

```rust
use ccsds_time_code_rs::ccsds_day_segmented_time_code::ccsds_day_segmented_time_code_mut::CcsdsDaySegmentedTimeCodeMut;

// P-field: 1958 January 1 epoch, 16-bit day segment, no submillisecond segment.
let mut buffer = [0u8; 7];

buffer[0] = 0b0100_0000;

let mut ccsds_day_segmented_time_code = match CcsdsDaySegmentedTimeCodeMut::new(&mut buffer) {
    Ok(ccsds_day_segmented_time_code) => ccsds_day_segmented_time_code,
    Err(ccsds_day_segmented_time_code_error) => panic!("invalid CCSDS day segmented time code: {:?}", ccsds_day_segmented_time_code_error),
};

let mut time_specification_field = ccsds_day_segmented_time_code.time_specification_field_mut();

if let Err(time_specification_field_error) = time_specification_field.set_day(24_000) {
    panic!("invalid day: {:?}", time_specification_field_error);
}

if let Err(time_specification_field_error) = time_specification_field.set_millisecond_of_day(43_200_000) {
    panic!("invalid millisecond of day: {:?}", time_specification_field_error);
}

if let Err(ccsds_day_segmented_time_code_error) = ccsds_day_segmented_time_code.validate() {
    panic!("invalid CCSDS day segmented time code: {:?}", ccsds_day_segmented_time_code_error);
}

assert_eq!(buffer, [0x40, 0x5D, 0xC0, 0x02, 0x93, 0x2E, 0x00]);
```

### Encoding and Decoding an ASCII Time Code

```rust
use ccsds_time_code_rs::ccsds_ascii_calendar_segmented_time_code::TimeSubset;
use ccsds_time_code_rs::ccsds_ascii_calendar_segmented_time_code::ascii_time_code_a::AsciiTimeCodeA;

let time_subset = TimeSubset {
    hour_of_day: Some(11),
    minute_of_hour: Some(20),
    second_of_minute: Some(54),
    decimal_fraction_of_second: Some(b"321"),
};

let ascii_time_code_a = match AsciiTimeCodeA::new(Some(1988), Some(1), Some(18), time_subset, true) {
    Ok(ascii_time_code_a) => ascii_time_code_a,
    Err(ascii_time_code_error) => panic!("invalid ASCII time code A: {:?}", ascii_time_code_error),
};

let mut buffer = [0u8; 32];

let length = match ascii_time_code_a.encode(&mut buffer) {
    Ok(length) => length,
    Err(ascii_time_code_error) => panic!("encoding failed: {:?}", ascii_time_code_error),
};

assert_eq!(&buffer[..length], b"1988-01-18T11:20:54.321Z");
assert_eq!(AsciiTimeCodeA::decode(&buffer[..length]), Ok(ascii_time_code_a));
```
