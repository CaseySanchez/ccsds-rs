//! Reads the P-field and the basic and fractional time units of a CCSDS Unsegmented Time Code through the `CcsdsUnsegmentedTimeCode` view.

use ccsds_time_code_rs::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCode;
use ccsds_time_code_rs::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodeIdentification;

// P-field: 1958 January 1 epoch, 4 octets of the basic time unit, 2 octets of the fractional time unit.
const CCSDS_UNSEGMENTED_TIME_CODE: [u8; 7] = [0x1E, 0x01, 0x02, 0x03, 0x04, 0x80, 0x00];

fn run() -> Result<(), &'static str> {
    let ccsds_unsegmented_time_code = match CcsdsUnsegmentedTimeCode::new(&CCSDS_UNSEGMENTED_TIME_CODE) {
        Ok(ccsds_unsegmented_time_code) => ccsds_unsegmented_time_code,
        Err(_) => return Err("invalid CCSDS unsegmented time code"),
    };

    if ccsds_unsegmented_time_code.validate().is_err() {
        return Err("invalid CCSDS unsegmented time code");
    }

    let time_code_preamble_field = ccsds_unsegmented_time_code.time_code_preamble_field();
    let time_specification_field = ccsds_unsegmented_time_code.time_specification_field();

    println!("reading_a_ccsds_unsegmented_time_code: {:?}, basic time unit {:#X} ({} octets), fractional time unit {:#X} ({} octets)", time_code_preamble_field.time_code_identification(), time_specification_field.basic_time_unit(), time_code_preamble_field.basic_time_unit_length(), time_specification_field.fractional_time_unit(), time_code_preamble_field.fractional_time_unit_length());

    if time_code_preamble_field.time_code_identification() != TimeCodeIdentification::CcsdsUnsegmentedTimeCode1958January1Epoch {
        return Err("unexpected time code identification");
    }

    if time_code_preamble_field.basic_time_unit_length() != 4 {
        return Err("unexpected basic time unit length");
    }

    if time_code_preamble_field.fractional_time_unit_length() != 2 {
        return Err("unexpected fractional time unit length");
    }

    if time_specification_field.basic_time_unit() != 0x0102_0304 {
        return Err("unexpected basic time unit");
    }

    if time_specification_field.fractional_time_unit() != 0x8000 {
        return Err("unexpected fractional time unit");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("reading_a_ccsds_unsegmented_time_code: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("reading_a_ccsds_unsegmented_time_code: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
