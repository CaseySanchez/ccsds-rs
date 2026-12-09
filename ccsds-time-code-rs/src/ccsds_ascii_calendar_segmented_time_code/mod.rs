pub mod ascii_time_code_a;
pub mod ascii_time_code_b;

use crate::range_of_segment_counters::validate_hour_of_day;
use crate::range_of_segment_counters::validate_minute_of_hour;
use crate::range_of_segment_counters::validate_second_of_minute;

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
pub const HYPHEN: u8 = b'-';

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
pub const COLON: u8 = b':';

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
pub const PERIOD: u8 = b'.';

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
pub const CALENDAR_TIME_SEPARATOR: u8 = b'T';

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
pub const TIME_CODE_TERMINATOR: u8 = b'Z';

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
pub const YEAR_SUBFIELD_LENGTH: usize = 4;

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
pub const MONTH_OF_YEAR_SUBFIELD_LENGTH: usize = 2;

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
pub const DAY_OF_MONTH_SUBFIELD_LENGTH: usize = 2;

/// CCSDS 301.0-B-4 - 3.5.1.2 ASCII Time Code B, Year/Day of Year Calendar Variation
pub const DAY_OF_YEAR_SUBFIELD_LENGTH: usize = 3;

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
pub const HOUR_OF_DAY_SUBFIELD_LENGTH: usize = 2;

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
pub const MINUTE_OF_HOUR_SUBFIELD_LENGTH: usize = 2;

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
pub const SECOND_OF_MINUTE_SUBFIELD_LENGTH: usize = 2;

pub(crate) const VARIABLE_SUBFIELD_LENGTH: usize = 0;

pub(crate) const TIME_SUBSET_SUBFIELD_LENGTHS: [usize; 4] = [HOUR_OF_DAY_SUBFIELD_LENGTH, MINUTE_OF_HOUR_SUBFIELD_LENGTH, SECOND_OF_MINUTE_SUBFIELD_LENGTH, VARIABLE_SUBFIELD_LENGTH];
pub(crate) const TIME_SUBSET_SEPARATORS: [u8; 4] = [0, COLON, COLON, PERIOD];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsciiTimeCodeError {
    InvalidLength,
    InvalidCharacter,
    InvalidSubset,
    InvalidYear,
    InvalidMonthOfYear,
    InvalidDayOfMonth,
    InvalidDayOfYear,
    InvalidHourOfDay,
    InvalidMinuteOfHour,
    InvalidSecondOfMinute,
    InvalidDecimalFractionOfSecond,
    BufferTooSmall,
}

/// CCSDS 301.0-B-4 - 3.5.1.3 Subsets of the Complete Time Codes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimeSubset<'a> {
    pub hour_of_day: Option<u8>,
    pub minute_of_hour: Option<u8>,
    pub second_of_minute: Option<u8>,
    pub decimal_fraction_of_second: Option<&'a [u8]>,
}

impl<'a> TimeSubset<'a> {
    /// CCSDS 301.0-B-4 - 3.5.1.3 Subsets of the Complete Time Codes
    pub(crate) fn subfields(&self) -> [Option<Subfield<'a>>; 4] {
        [
            self.hour_of_day.map(|hour_of_day| Subfield::Number(hour_of_day as u16)),
            self.minute_of_hour.map(|minute_of_hour| Subfield::Number(minute_of_hour as u16)),
            self.second_of_minute.map(|second_of_minute| Subfield::Number(second_of_minute as u16)),
            self.decimal_fraction_of_second.map(Subfield::Digits),
        ]
    }

    /// CCSDS 301.0-B-4 - 3.5.1.3 Subsets of the Complete Time Codes
    pub(crate) fn from_subfields(subfields: [Option<&'a [u8]>; 4]) -> Self {
        Self {
            hour_of_day: subfields[0].map(|hour_of_day| decimal(hour_of_day) as u8),
            minute_of_hour: subfields[1].map(|minute_of_hour| decimal(minute_of_hour) as u8),
            second_of_minute: subfields[2].map(|second_of_minute| decimal(second_of_minute) as u8),
            decimal_fraction_of_second: subfields[3],
        }
    }

    /// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
    pub(crate) fn validate(&self) -> Result<(), AsciiTimeCodeError> {
        if let Some(hour_of_day) = self.hour_of_day
            && !validate_hour_of_day(hour_of_day)
        {
            return Err(AsciiTimeCodeError::InvalidHourOfDay);
        }

        if let Some(minute_of_hour) = self.minute_of_hour
            && !validate_minute_of_hour(minute_of_hour)
        {
            return Err(AsciiTimeCodeError::InvalidMinuteOfHour);
        }

        if let Some(second_of_minute) = self.second_of_minute
            && !validate_second_of_minute(second_of_minute)
        {
            return Err(AsciiTimeCodeError::InvalidSecondOfMinute);
        }

        if let Some(decimal_fraction_of_second) = self.decimal_fraction_of_second
            && (decimal_fraction_of_second.is_empty() || !decimal_fraction_of_second.iter().all(u8::is_ascii_digit))
        {
            return Err(AsciiTimeCodeError::InvalidDecimalFractionOfSecond);
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Subfield<'a> {
    Number(u16),
    Digits(&'a [u8]),
}

pub(crate) fn decimal(digits: &[u8]) -> u16 {
    let mut value = 0u16;

    for digit in digits {
        value = value * 10 + (digit - b'0') as u16;
    }

    value
}

/// CCSDS 301.0-B-4 - 3.5.1.3 Subsets of the Complete Time Codes
pub(crate) fn validate_subset<const N: usize>(presence: [bool; N]) -> Result<Option<(usize, usize)>, AsciiTimeCodeError> {
    let first = match presence.iter().position(|present| *present) {
        Some(first) => first,
        None => return Ok(None),
    };

    let mut last = first;

    while last + 1 < N && presence[last + 1] {
        last += 1;
    }

    if presence.iter().skip(last + 1).any(|present| *present) {
        return Err(AsciiTimeCodeError::InvalidSubset);
    }

    Ok(Some((first, last)))
}

/// CCSDS 301.0-B-4 - 3.5.1.3 Subsets of the Complete Time Codes
pub(crate) fn validate_subsets(calendar_subset: Option<(usize, usize)>, calendar_subfield_count: usize, time_subset: Option<(usize, usize)>) -> Result<(), AsciiTimeCodeError> {
    match (calendar_subset, time_subset) {
        (None, None) => Err(AsciiTimeCodeError::InvalidSubset),
        (Some((_, calendar_last)), Some((time_first, _))) => {
            if calendar_last + 1 != calendar_subfield_count || time_first != 0 {
                return Err(AsciiTimeCodeError::InvalidSubset);
            }

            Ok(())
        },
        _ => Ok(()),
    }
}

/// CCSDS 301.0-B-4 - 3.5.1.3 Subsets of the Complete Time Codes
pub(crate) fn parse_subfields<'a, const N: usize>(buffer: &'a [u8], subfield_lengths: [usize; N], separators: [u8; N]) -> Result<[Option<&'a [u8]>; N], AsciiTimeCodeError> {
    let mut subfields: [Option<&'a [u8]>; N] = [None; N];
    let mut position = 0usize;
    let mut index = 0usize;

    while index + 1 < N && position < buffer.len() && buffer[position] == separators[index + 1] {
        position += 1;
        index += 1;
    }

    loop {
        let subfield_start = position;

        let subfield_end = if subfield_lengths[index] == VARIABLE_SUBFIELD_LENGTH {
            subfield_start + buffer.iter().skip(subfield_start).take_while(|octet| octet.is_ascii_digit()).count()
        } else {
            subfield_start + subfield_lengths[index]
        };

        if subfield_end == subfield_start || subfield_end > buffer.len() {
            return Err(AsciiTimeCodeError::InvalidLength);
        }

        if !buffer[subfield_start..subfield_end].iter().all(u8::is_ascii_digit) {
            return Err(AsciiTimeCodeError::InvalidCharacter);
        }

        subfields[index] = Some(&buffer[subfield_start..subfield_end]);
        position = subfield_end;

        if index + 1 < N && position < buffer.len() && buffer[position] == separators[index + 1] {
            position += 1;
            index += 1;
        } else {
            break;
        }
    }

    if position != buffer.len() {
        return Err(AsciiTimeCodeError::InvalidCharacter);
    }

    Ok(subfields)
}

/// CCSDS 301.0-B-4 - 3.5.1.3 Subsets of the Complete Time Codes
pub(crate) fn encode_subfields<const N: usize>(buffer: &mut [u8], position: &mut usize, subfield_lengths: [usize; N], separators: [u8; N], subfields: [Option<Subfield<'_>>; N]) -> Result<(), AsciiTimeCodeError> {
    let last = match subfields.iter().rposition(Option::is_some) {
        Some(last) => last,
        None => return Ok(()),
    };

    for index in 0..N {
        if index > 0
            && index <= last
            && let Err(ascii_time_code_error) = encode_octet(buffer, position, separators[index])
        {
            return Err(ascii_time_code_error);
        }

        match subfields[index] {
            Some(Subfield::Number(number)) => {
                let subfield_start = *position;
                let subfield_end = subfield_start + subfield_lengths[index];

                if subfield_end > buffer.len() {
                    return Err(AsciiTimeCodeError::BufferTooSmall);
                }

                let mut remaining_number = number;

                for octet in buffer[subfield_start..subfield_end].iter_mut().rev() {
                    *octet = b'0' + (remaining_number % 10) as u8;
                    remaining_number /= 10;
                }

                *position = subfield_end;
            },
            Some(Subfield::Digits(digits)) => {
                let subfield_start = *position;
                let subfield_end = subfield_start + digits.len();

                if subfield_end > buffer.len() {
                    return Err(AsciiTimeCodeError::BufferTooSmall);
                }

                buffer[subfield_start..subfield_end].copy_from_slice(digits);
                *position = subfield_end;
            },
            None => {},
        }
    }

    Ok(())
}

pub(crate) fn encode_octet(buffer: &mut [u8], position: &mut usize, octet: u8) -> Result<(), AsciiTimeCodeError> {
    if *position >= buffer.len() {
        return Err(AsciiTimeCodeError::BufferTooSmall);
    }

    buffer[*position] = octet;
    *position += 1;

    Ok(())
}

pub(crate) type SplitTimeCode<'a> = (&'a [u8], Option<&'a [u8]>, bool);

/// CCSDS 301.0-B-4 - 3.5.1.3 Subsets of the Complete Time Codes
pub(crate) fn split_time_code(buffer: &[u8]) -> Result<SplitTimeCode<'_>, AsciiTimeCodeError> {
    let (time_code, time_code_terminator) = match buffer.split_last() {
        Some((&TIME_CODE_TERMINATOR, time_code)) => (time_code, true),
        Some(_) => (buffer, false),
        None => return Err(AsciiTimeCodeError::InvalidLength),
    };

    match time_code.iter().position(|octet| *octet == CALENDAR_TIME_SEPARATOR) {
        Some(calendar_time_separator_position) => {
            let calendar_subset_start = 0usize;
            let calendar_subset_end = calendar_time_separator_position;
            let time_subset_start = calendar_subset_end + 1;
            let time_subset_end = time_code.len();

            Ok((&time_code[calendar_subset_start..calendar_subset_end], Some(&time_code[time_subset_start..time_subset_end]), time_code_terminator))
        },
        None => Ok((time_code, None, time_code_terminator)),
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_ascii_calendar_segmented_time_code::AsciiTimeCodeError;
    use crate::ccsds_ascii_calendar_segmented_time_code::TIME_SUBSET_SEPARATORS;
    use crate::ccsds_ascii_calendar_segmented_time_code::TIME_SUBSET_SUBFIELD_LENGTHS;
    use crate::ccsds_ascii_calendar_segmented_time_code::TimeSubset;
    use crate::ccsds_ascii_calendar_segmented_time_code::parse_subfields;
    use crate::ccsds_ascii_calendar_segmented_time_code::validate_subset;

    #[test]
    fn parses_time_subsets() {
        assert_eq!(parse_subfields(b"17:20:43.123", TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS), Ok([Some(&b"17"[..]), Some(&b"20"[..]), Some(&b"43"[..]), Some(&b"123"[..])]));
        assert_eq!(parse_subfields(b"17:20", TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS), Ok([Some(&b"17"[..]), Some(&b"20"[..]), None, None]));
        assert_eq!(parse_subfields(b":20:43", TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS), Ok([None, Some(&b"20"[..]), Some(&b"43"[..]), None]));
        assert_eq!(parse_subfields(b"::.5", TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS), Ok([None, None, None, Some(&b"5"[..])]));
    }

    #[test]
    fn rejects_malformed_time_subsets() {
        assert_eq!(parse_subfields(b"1", TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS), Err(AsciiTimeCodeError::InvalidLength));
        assert_eq!(parse_subfields(b"17:", TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS), Err(AsciiTimeCodeError::InvalidLength));
        assert_eq!(parse_subfields(b"17:20:43.", TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS), Err(AsciiTimeCodeError::InvalidLength));
        assert_eq!(parse_subfields(b"1x", TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS), Err(AsciiTimeCodeError::InvalidCharacter));
        assert_eq!(parse_subfields(b"17-20", TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS), Err(AsciiTimeCodeError::InvalidCharacter));
    }

    #[test]
    fn requires_contiguous_subfields() {
        assert_eq!(validate_subset([false, true, true, false]), Ok(Some((1, 2))));
        assert_eq!(validate_subset([false, false, false, false]), Ok(None));
        assert_eq!(validate_subset([true, false, true, false]), Err(AsciiTimeCodeError::InvalidSubset));
    }

    #[test]
    fn validates_time_subset_ranges() {
        assert_eq!(TimeSubset { hour_of_day: Some(24), ..TimeSubset::default() }.validate(), Err(AsciiTimeCodeError::InvalidHourOfDay));
        assert_eq!(TimeSubset { minute_of_hour: Some(60), ..TimeSubset::default() }.validate(), Err(AsciiTimeCodeError::InvalidMinuteOfHour));
        assert_eq!(TimeSubset { second_of_minute: Some(61), ..TimeSubset::default() }.validate(), Err(AsciiTimeCodeError::InvalidSecondOfMinute));
        assert_eq!(TimeSubset { decimal_fraction_of_second: Some(b""), ..TimeSubset::default() }.validate(), Err(AsciiTimeCodeError::InvalidDecimalFractionOfSecond));
        assert_eq!(TimeSubset { decimal_fraction_of_second: Some(b"1a"), ..TimeSubset::default() }.validate(), Err(AsciiTimeCodeError::InvalidDecimalFractionOfSecond));
        assert_eq!(TimeSubset { second_of_minute: Some(60), ..TimeSubset::default() }.validate(), Ok(()));
    }
}
