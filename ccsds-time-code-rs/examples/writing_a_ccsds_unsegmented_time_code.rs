//! Writes the P-field of a CCSDS Unsegmented Time Code, then the basic and fractional time units through the `CcsdsUnsegmentedTimeCodeMut` view.

use ccsds_time_code_rs::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code_mut::CcsdsUnsegmentedTimeCodeMut;
use ccsds_time_code_rs::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM;
use ccsds_time_code_rs::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodeIdentification;
use ccsds_time_code_rs::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldExtension;
use ccsds_time_code_rs::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;

// One octet of P-field, 4 octets of the basic time unit, and 2 octets of the fractional time unit.
const CCSDS_UNSEGMENTED_TIME_CODE_LENGTH: usize = 7;
const BASIC_TIME_UNIT: u64 = 0x0102_0304;
const FRACTIONAL_TIME_UNIT: u128 = 0x8000;

fn run() -> Result<(), &'static str> {
    let mut buffer = [0u8; CCSDS_UNSEGMENTED_TIME_CODE_LENGTH];

    // The length of the T-field follows from the P-field, so the P-field is written before the view of the whole time code is constructed.
    let time_code_preamble_field_start = 0;
    let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM;

    let mut time_code_preamble_field = match TimeCodePreambleFieldMut::new(&mut buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
        Ok(time_code_preamble_field) => time_code_preamble_field,
        Err(_) => return Err("invalid time code preamble field"),
    };

    if time_code_preamble_field.set_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::NotExtended).is_err() {
        return Err("invalid time code preamble field extension");
    }

    // 1958 January 1 epoch.
    if time_code_preamble_field.set_time_code_identification(TimeCodeIdentification::CcsdsUnsegmentedTimeCode1958January1Epoch).is_err() {
        return Err("invalid time code identification");
    }

    if time_code_preamble_field.set_number_of_octets_of_the_basic_time_unit_minus_one(3).is_err() {
        return Err("invalid number of octets of the basic time unit");
    }

    if time_code_preamble_field.set_number_of_octets_of_the_fractional_time_unit(2).is_err() {
        return Err("invalid number of octets of the fractional time unit");
    }

    let mut ccsds_unsegmented_time_code = match CcsdsUnsegmentedTimeCodeMut::new(&mut buffer) {
        Ok(ccsds_unsegmented_time_code) => ccsds_unsegmented_time_code,
        Err(_) => return Err("invalid CCSDS unsegmented time code"),
    };

    if ccsds_unsegmented_time_code.validate().is_err() {
        return Err("invalid CCSDS unsegmented time code");
    }

    let mut time_specification_field = ccsds_unsegmented_time_code.time_specification_field_mut();

    if time_specification_field.set_basic_time_unit(BASIC_TIME_UNIT).is_err() {
        return Err("invalid basic time unit");
    }

    if time_specification_field.set_fractional_time_unit(FRACTIONAL_TIME_UNIT).is_err() {
        return Err("invalid fractional time unit");
    }

    println!("writing_a_ccsds_unsegmented_time_code: CCSDS Unsegmented Time Code {:02X?}", ccsds_unsegmented_time_code.buffer());

    if buffer != [0x1E, 0x01, 0x02, 0x03, 0x04, 0x80, 0x00] {
        return Err("unexpected CCSDS unsegmented time code");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("writing_a_ccsds_unsegmented_time_code: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("writing_a_ccsds_unsegmented_time_code: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
