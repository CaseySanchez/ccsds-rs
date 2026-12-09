use crate::ccsds_ascii_calendar_segmented_time_code::CALENDAR_TIME_SEPARATOR;
use crate::ccsds_ascii_calendar_segmented_time_code::DAY_OF_MONTH_SUBFIELD_LENGTH;
use crate::ccsds_ascii_calendar_segmented_time_code::HYPHEN;
use crate::ccsds_ascii_calendar_segmented_time_code::MONTH_OF_YEAR_SUBFIELD_LENGTH;
use crate::ccsds_ascii_calendar_segmented_time_code::Subfield;
use crate::ccsds_ascii_calendar_segmented_time_code::TIME_CODE_TERMINATOR;
use crate::ccsds_ascii_calendar_segmented_time_code::TIME_SUBSET_SEPARATORS;
use crate::ccsds_ascii_calendar_segmented_time_code::TIME_SUBSET_SUBFIELD_LENGTHS;
use crate::ccsds_ascii_calendar_segmented_time_code::YEAR_SUBFIELD_LENGTH;
use crate::ccsds_ascii_calendar_segmented_time_code::decimal;
use crate::ccsds_ascii_calendar_segmented_time_code::encode_octet;
use crate::ccsds_ascii_calendar_segmented_time_code::encode_subfields;
use crate::ccsds_ascii_calendar_segmented_time_code::parse_subfields;
use crate::ccsds_ascii_calendar_segmented_time_code::split_time_code;
use crate::ccsds_ascii_calendar_segmented_time_code::validate_subset;
use crate::ccsds_ascii_calendar_segmented_time_code::validate_subsets;
use crate::range_of_segment_counters::validate_day_of_month;
use crate::range_of_segment_counters::validate_month_of_year;
use crate::range_of_segment_counters::validate_year;

pub use crate::ccsds_ascii_calendar_segmented_time_code::AsciiTimeCodeError;
pub use crate::ccsds_ascii_calendar_segmented_time_code::TimeSubset;

const CALENDAR_SUBSET_SUBFIELD_LENGTHS: [usize; 3] = [YEAR_SUBFIELD_LENGTH, MONTH_OF_YEAR_SUBFIELD_LENGTH, DAY_OF_MONTH_SUBFIELD_LENGTH];
const CALENDAR_SUBSET_SEPARATORS: [u8; 3] = [0, HYPHEN, HYPHEN];

/// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsciiTimeCodeA<'a> {
    pub year: Option<u16>,
    pub month_of_year: Option<u8>,
    pub day_of_month: Option<u8>,
    pub time_subset: TimeSubset<'a>,
    pub time_code_terminator: bool,
}

impl<'a> AsciiTimeCodeA<'a> {
    /// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
    pub fn new(year: Option<u16>, month_of_year: Option<u8>, day_of_month: Option<u8>, time_subset: TimeSubset<'a>, time_code_terminator: bool) -> Result<Self, AsciiTimeCodeError> {
        let ascii_time_code_a = Self {
            year,
            month_of_year,
            day_of_month,
            time_subset,
            time_code_terminator,
        };

        if let Err(ascii_time_code_error) = ascii_time_code_a.validate() {
            return Err(ascii_time_code_error);
        }

        Ok(ascii_time_code_a)
    }

    /// CCSDS 301.0-B-4 - 3.5.1.3 Subsets of the Complete Time Codes
    fn validate(&self) -> Result<(), AsciiTimeCodeError> {
        let calendar_subset = match validate_subset([self.year.is_some(), self.month_of_year.is_some(), self.day_of_month.is_some()]) {
            Ok(calendar_subset) => calendar_subset,
            Err(ascii_time_code_error) => return Err(ascii_time_code_error),
        };

        let time_subset = match validate_subset(self.time_subset.subfields().map(|subfield| subfield.is_some())) {
            Ok(time_subset) => time_subset,
            Err(ascii_time_code_error) => return Err(ascii_time_code_error),
        };

        if let Err(ascii_time_code_error) = validate_subsets(calendar_subset, CALENDAR_SUBSET_SUBFIELD_LENGTHS.len(), time_subset) {
            return Err(ascii_time_code_error);
        }

        if let Some(year) = self.year
            && !validate_year(year)
        {
            return Err(AsciiTimeCodeError::InvalidYear);
        }

        if let Some(month_of_year) = self.month_of_year
            && !validate_month_of_year(month_of_year)
        {
            return Err(AsciiTimeCodeError::InvalidMonthOfYear);
        }

        if let Some(day_of_month) = self.day_of_month
            && !validate_day_of_month(self.year, self.month_of_year, day_of_month)
        {
            return Err(AsciiTimeCodeError::InvalidDayOfMonth);
        }

        self.time_subset.validate()
    }

    /// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
    pub fn decode(buffer: &'a [u8]) -> Result<Self, AsciiTimeCodeError> {
        let (calendar_subset_buffer, time_subset_buffer, time_code_terminator) = match split_time_code(buffer) {
            Ok(buffers) => buffers,
            Err(ascii_time_code_error) => return Err(ascii_time_code_error),
        };

        let (calendar_subfields, time_subfields) = match time_subset_buffer {
            Some(time_subset_buffer) => {
                let calendar_subfields = match parse_subfields(calendar_subset_buffer, CALENDAR_SUBSET_SUBFIELD_LENGTHS, CALENDAR_SUBSET_SEPARATORS) {
                    Ok(calendar_subfields) => calendar_subfields,
                    Err(ascii_time_code_error) => return Err(ascii_time_code_error),
                };

                let time_subfields = match parse_subfields(time_subset_buffer, TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS) {
                    Ok(time_subfields) => time_subfields,
                    Err(ascii_time_code_error) => return Err(ascii_time_code_error),
                };

                (calendar_subfields, time_subfields)
            },
            None => {
                match parse_subfields(calendar_subset_buffer, CALENDAR_SUBSET_SUBFIELD_LENGTHS, CALENDAR_SUBSET_SEPARATORS) {
                    Ok(calendar_subfields) => (calendar_subfields, [None; 4]),
                    Err(_) => {
                        match parse_subfields(calendar_subset_buffer, TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS) {
                            Ok(time_subfields) => ([None; 3], time_subfields),
                            Err(ascii_time_code_error) => return Err(ascii_time_code_error),
                        }
                    },
                }
            },
        };

        Self::new(calendar_subfields[0].map(decimal), calendar_subfields[1].map(|month_of_year| decimal(month_of_year) as u8), calendar_subfields[2].map(|day_of_month| decimal(day_of_month) as u8), TimeSubset::from_subfields(time_subfields), time_code_terminator)
    }

    /// CCSDS 301.0-B-4 - 3.5.1.1 ASCII Time Code A, Month/Day of Month Calendar Variation
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, AsciiTimeCodeError> {
        if let Err(ascii_time_code_error) = self.validate() {
            return Err(ascii_time_code_error);
        }

        let calendar_subfields = [self.year.map(Subfield::Number), self.month_of_year.map(|month_of_year| Subfield::Number(month_of_year as u16)), self.day_of_month.map(|day_of_month| Subfield::Number(day_of_month as u16))];
        let time_subfields = self.time_subset.subfields();
        let mut position = 0usize;

        if let Err(ascii_time_code_error) = encode_subfields(buffer, &mut position, CALENDAR_SUBSET_SUBFIELD_LENGTHS, CALENDAR_SUBSET_SEPARATORS, calendar_subfields) {
            return Err(ascii_time_code_error);
        }

        if calendar_subfields.iter().any(Option::is_some)
            && time_subfields.iter().any(Option::is_some)
            && let Err(ascii_time_code_error) = encode_octet(buffer, &mut position, CALENDAR_TIME_SEPARATOR)
        {
            return Err(ascii_time_code_error);
        }

        if let Err(ascii_time_code_error) = encode_subfields(buffer, &mut position, TIME_SUBSET_SUBFIELD_LENGTHS, TIME_SUBSET_SEPARATORS, time_subfields) {
            return Err(ascii_time_code_error);
        }

        if self.time_code_terminator
            && let Err(ascii_time_code_error) = encode_octet(buffer, &mut position, TIME_CODE_TERMINATOR)
        {
            return Err(ascii_time_code_error);
        }

        Ok(position)
    }
}

#[cfg(test)]
mod test {
    use crate::ccsds_ascii_calendar_segmented_time_code::ascii_time_code_a::AsciiTimeCodeA;
    use crate::ccsds_ascii_calendar_segmented_time_code::ascii_time_code_a::AsciiTimeCodeError;
    use crate::ccsds_ascii_calendar_segmented_time_code::ascii_time_code_a::TimeSubset;

    fn round_trip(text: &[u8]) -> AsciiTimeCodeA<'_> {
        let ascii_time_code_a = match AsciiTimeCodeA::decode(text) {
            Ok(ascii_time_code_a) => ascii_time_code_a,
            Err(ascii_time_code_error) => panic!("invalid time code {:?}: {:?}", text, ascii_time_code_error),
        };

        let mut buffer = [0u8; 64];

        match ascii_time_code_a.encode(&mut buffer) {
            Ok(length) => assert_eq!(&buffer[..length], text),
            Err(ascii_time_code_error) => panic!("encoding failed: {:?}", ascii_time_code_error),
        }

        ascii_time_code_a
    }

    #[test]
    fn decodes_complete_time_code() {
        let ascii_time_code_a = round_trip(b"1988-01-18T17:20:43.123456Z");

        assert_eq!(ascii_time_code_a.year, Some(1988));
        assert_eq!(ascii_time_code_a.month_of_year, Some(1));
        assert_eq!(ascii_time_code_a.day_of_month, Some(18));
        assert_eq!(ascii_time_code_a.time_subset.hour_of_day, Some(17));
        assert_eq!(ascii_time_code_a.time_subset.minute_of_hour, Some(20));
        assert_eq!(ascii_time_code_a.time_subset.second_of_minute, Some(43));
        assert_eq!(ascii_time_code_a.time_subset.decimal_fraction_of_second, Some(&b"123456"[..]));
        assert!(ascii_time_code_a.time_code_terminator);
    }

    #[test]
    fn decodes_subsets() {
        for text in [&b"1988-01-18"[..], b"1988-01", b"1988", b"-01-18", b"--18", b"-01", b"17:20:43.5", b"17:20:43", b"17", b":20:43", b"::43.1", b"1988-01-18T17", b"1988-01-18T17:20Z", b"1988Z"] {
            round_trip(text);
        }

        assert_eq!(round_trip(b"--18").day_of_month, Some(18));
        assert_eq!(round_trip(b"::43.1").time_subset.second_of_minute, Some(43));
    }

    #[test]
    fn rejects_combined_subsets_truncated_around_calendar_time_separator() {
        assert_eq!(AsciiTimeCodeA::decode(b"1988-01T17:20").err(), Some(AsciiTimeCodeError::InvalidSubset));
        assert_eq!(AsciiTimeCodeA::decode(b"1988-01-18T:20").err(), Some(AsciiTimeCodeError::InvalidSubset));
        assert_eq!(AsciiTimeCodeA::decode(b"T17:20").err(), Some(AsciiTimeCodeError::InvalidLength));
    }

    #[test]
    fn rejects_values_outside_range_of_segment_counters() {
        assert_eq!(AsciiTimeCodeA::decode(b"0000").err(), Some(AsciiTimeCodeError::InvalidYear));
        assert_eq!(AsciiTimeCodeA::decode(b"1988-13").err(), Some(AsciiTimeCodeError::InvalidMonthOfYear));
        assert_eq!(AsciiTimeCodeA::decode(b"2023-02-29").err(), Some(AsciiTimeCodeError::InvalidDayOfMonth));
        assert_eq!(AsciiTimeCodeA::decode(b"--32").err(), Some(AsciiTimeCodeError::InvalidDayOfMonth));
        assert_eq!(AsciiTimeCodeA::decode(b"24").err(), Some(AsciiTimeCodeError::InvalidHourOfDay));
        assert_eq!(AsciiTimeCodeA::decode(b"23:59:61").err(), Some(AsciiTimeCodeError::InvalidSecondOfMinute));
        assert!(AsciiTimeCodeA::decode(b"2024-02-29T23:59:60").is_ok());
    }

    #[test]
    fn rejects_malformed_time_codes() {
        assert_eq!(AsciiTimeCodeA::decode(b"").err(), Some(AsciiTimeCodeError::InvalidLength));
        assert_eq!(AsciiTimeCodeA::decode(b"88-01-18").err(), Some(AsciiTimeCodeError::InvalidCharacter));
        assert_eq!(AsciiTimeCodeA::decode(b"1988-1-18").err(), Some(AsciiTimeCodeError::InvalidCharacter));
    }

    #[test]
    fn rejects_non_contiguous_subfields() {
        assert_eq!(AsciiTimeCodeA::new(Some(1988), None, Some(18), TimeSubset::default(), false).err(), Some(AsciiTimeCodeError::InvalidSubset));
        assert_eq!(AsciiTimeCodeA::new(None, None, None, TimeSubset::default(), false).err(), Some(AsciiTimeCodeError::InvalidSubset));
    }

    #[test]
    fn rejects_buffer_too_small() {
        match AsciiTimeCodeA::decode(b"1988-01-18") {
            Ok(ascii_time_code_a) => assert_eq!(ascii_time_code_a.encode(&mut [0u8; 9]).err(), Some(AsciiTimeCodeError::BufferTooSmall)),
            Err(ascii_time_code_error) => panic!("invalid time code: {:?}", ascii_time_code_error),
        }
    }
}
