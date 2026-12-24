//! Encodes an ASCII Time Code A into a caller-supplied buffer and decodes it back.

use ccsds_time_code_rs::ccsds_ascii_calendar_segmented_time_code::TimeSubset;
use ccsds_time_code_rs::ccsds_ascii_calendar_segmented_time_code::ascii_time_code_a::AsciiTimeCodeA;

const ASCII_TIME_CODE_BUFFER_LENGTH: usize = 32;
const ASCII_TIME_CODE_A: &[u8] = b"1988-01-18T11:20:54.321Z";

fn run() -> Result<(), &'static str> {
    let time_subset = TimeSubset {
        hour_of_day: Some(11),
        minute_of_hour: Some(20),
        second_of_minute: Some(54),
        decimal_fraction_of_second: Some(b"321"),
    };

    // 1988 January 18 with the time code terminator "Z".
    let ascii_time_code_a = match AsciiTimeCodeA::new(Some(1988), Some(1), Some(18), time_subset, true) {
        Ok(ascii_time_code_a) => ascii_time_code_a,
        Err(_) => return Err("invalid ASCII time code A"),
    };

    let mut buffer = [0u8; ASCII_TIME_CODE_BUFFER_LENGTH];

    let ascii_time_code_length = match ascii_time_code_a.encode(&mut buffer) {
        Ok(ascii_time_code_length) => ascii_time_code_length,
        Err(_) => return Err("encoding failed"),
    };

    let ascii_time_code = &buffer[..ascii_time_code_length];

    println!("encoding_and_decoding_an_ascii_time_code: ASCII Time Code A {}", core::str::from_utf8(ascii_time_code).unwrap_or("<invalid>"));

    if ascii_time_code != ASCII_TIME_CODE_A {
        return Err("unexpected ASCII time code A");
    }

    match AsciiTimeCodeA::decode(ascii_time_code) {
        Ok(decoded_ascii_time_code_a) => {
            println!("encoding_and_decoding_an_ascii_time_code: {decoded_ascii_time_code_a:?}");

            if decoded_ascii_time_code_a != ascii_time_code_a {
                return Err("decoded ASCII time code A differs");
            }
        },
        Err(_) => return Err("decoding failed"),
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("encoding_and_decoding_an_ascii_time_code: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("encoding_and_decoding_an_ascii_time_code: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
