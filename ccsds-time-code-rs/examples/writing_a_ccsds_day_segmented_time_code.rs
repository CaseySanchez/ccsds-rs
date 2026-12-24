//! Writes the P-field, day, and millisecond of day of a CCSDS Day Segmented Time Code through the `CcsdsDaySegmentedTimeCodeMut` view.

use ccsds_time_code_rs::ccsds_day_segmented_time_code::ccsds_day_segmented_time_code_mut::CcsdsDaySegmentedTimeCodeMut;
use ccsds_time_code_rs::ccsds_day_segmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH;
use ccsds_time_code_rs::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::EpochIdentification;
use ccsds_time_code_rs::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::LengthOfDaySegment;
use ccsds_time_code_rs::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::LengthOfSubmillisecondSegment;
use ccsds_time_code_rs::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodeIdentification;
use ccsds_time_code_rs::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldExtension;
use ccsds_time_code_rs::ccsds_day_segmented_time_code::time_code_preamble_field::time_code_preamble_field_mut::TimeCodePreambleFieldMut;

// One octet of P-field, a 16-bit day segment, and a 32-bit millisecond of day segment.
const CCSDS_DAY_SEGMENTED_TIME_CODE_LENGTH: usize = 7;
const DAY: u32 = 24_000;
const MILLISECOND_OF_DAY: u32 = 43_200_000;

fn run() -> Result<(), &'static str> {
    let mut buffer = [0u8; CCSDS_DAY_SEGMENTED_TIME_CODE_LENGTH];

    // The length of the T-field follows from the P-field, so the P-field is written before the view of the whole time code is constructed.
    let time_code_preamble_field_start = 0;
    let time_code_preamble_field_end = time_code_preamble_field_start + TIME_CODE_PREAMBLE_FIELD_LENGTH;

    let mut time_code_preamble_field = match TimeCodePreambleFieldMut::new(&mut buffer[time_code_preamble_field_start..time_code_preamble_field_end]) {
        Ok(time_code_preamble_field) => time_code_preamble_field,
        Err(_) => return Err("invalid time code preamble field"),
    };

    if time_code_preamble_field.set_time_code_preamble_field_extension(TimeCodePreambleFieldExtension::NotExtended).is_err() {
        return Err("invalid time code preamble field extension");
    }

    if time_code_preamble_field.set_time_code_identification(TimeCodeIdentification::CcsdsDaySegmentedTimeCode).is_err() {
        return Err("invalid time code identification");
    }

    time_code_preamble_field.set_epoch_identification(EpochIdentification::Epoch1958January1);
    time_code_preamble_field.set_length_of_day_segment(LengthOfDaySegment::SixteenBit);

    if time_code_preamble_field.set_length_of_submillisecond_segment(LengthOfSubmillisecondSegment::Absent).is_err() {
        return Err("invalid length of submillisecond segment");
    }

    let mut ccsds_day_segmented_time_code = match CcsdsDaySegmentedTimeCodeMut::new(&mut buffer) {
        Ok(ccsds_day_segmented_time_code) => ccsds_day_segmented_time_code,
        Err(_) => return Err("invalid CCSDS day segmented time code"),
    };

    let mut time_specification_field = ccsds_day_segmented_time_code.time_specification_field_mut();

    if time_specification_field.set_day(DAY).is_err() {
        return Err("invalid day");
    }

    if time_specification_field.set_millisecond_of_day(MILLISECOND_OF_DAY).is_err() {
        return Err("invalid millisecond of day");
    }

    // The millisecond of day is constrained, so the time code is validated once its fields are written.
    if ccsds_day_segmented_time_code.validate().is_err() {
        return Err("invalid CCSDS day segmented time code");
    }

    println!("writing_a_ccsds_day_segmented_time_code: CCSDS Day Segmented Time Code {:02X?}", ccsds_day_segmented_time_code.buffer());

    if buffer != [0x40, 0x5D, 0xC0, 0x02, 0x93, 0x2E, 0x00] {
        return Err("unexpected CCSDS day segmented time code");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("writing_a_ccsds_day_segmented_time_code: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("writing_a_ccsds_day_segmented_time_code: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
