use crate::ccsds_ascii_calendar_segmented_time_code::CALENDAR_TIME_SEPARATOR;
use crate::ccsds_ascii_calendar_segmented_time_code::DAY_OF_YEAR_SUBFIELD_LENGTH;
use crate::ccsds_ascii_calendar_segmented_time_code::HYPHEN;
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
use crate::range_of_segment_counters::validate_day_of_year;
use crate::range_of_segment_counters::validate_year;

pub use crate::ccsds_ascii_calendar_segmented_time_code::AsciiTimeCodeError;
pub use crate::ccsds_ascii_calendar_segmented_time_code::TimeSubset;

const CALENDAR_SUBSET_SUBFIELD_LENGTHS: [usize; 2] = [YEAR_SUBFIELD_LENGTH, DAY_OF_YEAR_SUBFIELD_LENGTH];
const CALENDAR_SUBSET_SEPARATORS: [u8; 2] = [0, HYPHEN];

/// CCSDS 301.0-B-4 - 3.5.1.2 ASCII Time Code B, Year/Day of Year Calendar Variation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsciiTimeCodeB<'a> {
    pub year: Option<u16>,
    pub day_of_year: Option<u16>,
    pub time_subset: TimeSubset<'a>,
    pub time_code_terminator: bool,
}

impl<'a> AsciiTimeCodeB<'a> {
    /// CCSDS 301.0-B-4 - 3.5.1.2 ASCII Time Code B, Year/Day of Year Calendar Variation
    pub fn new(year: Option<u16>, day_of_year: Option<u16>, time_subset: TimeSubset<'a>, time_code_terminator: bool) -> Result<Self, AsciiTimeCodeError> {
        let ascii_time_code_b = Self {
            year,
            day_of_year,
            time_subset,
            time_code_terminator,
        };

        if let Err(ascii_time_code_error) = ascii_time_code_b.validate() {
            return Err(ascii_time_code_error);
        }

        Ok(ascii_time_code_b)
    }

    /// CCSDS 301.0-B-4 - 3.5.1.3 Subsets of the Complete Time Codes
    fn validate(&self) -> Result<(), AsciiTimeCodeError> {
        let calendar_subset = match validate_subset([self.year.is_some(), self.day_of_year.is_some()]) {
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

        if let Some(day_of_year) = self.day_of_year
            && !validate_day_of_year(self.year, day_of_year)
        {
            return Err(AsciiTimeCodeError::InvalidDayOfYear);
        }

        self.time_subset.validate()
    }

    /// CCSDS 301.0-B-4 - 3.5.1.2 ASCII Time Code B, Year/Day of Year Calendar Variation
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
                            Ok(time_subfields) => ([None; 2], time_subfields),
                            Err(ascii_time_code_error) => return Err(ascii_time_code_error),
                        }
                    },
                }
            },
        };

        Self::new(calendar_subfields[0].map(decimal), calendar_subfields[1].map(decimal), TimeSubset::from_subfields(time_subfields), time_code_terminator)
    }

    /// CCSDS 301.0-B-4 - 3.5.1.2 ASCII Time Code B, Year/Day of Year Calendar Variation
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, AsciiTimeCodeError> {
        if let Err(ascii_time_code_error) = self.validate() {
            return Err(ascii_time_code_error);
        }

        let calendar_subfields = [self.year.map(Subfield::Number), self.day_of_year.map(Subfield::Number)];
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
    use crate::ccsds_ascii_calendar_segmented_time_code::ascii_time_code_b::AsciiTimeCodeB;
    use crate::ccsds_ascii_calendar_segmented_time_code::ascii_time_code_b::AsciiTimeCodeError;
    use crate::ccsds_ascii_calendar_segmented_time_code::ascii_time_code_b::TimeSubset;

    fn round_trip(text: &[u8]) -> AsciiTimeCodeB<'_> {
        let ascii_time_code_b = match AsciiTimeCodeB::decode(text) {
            Ok(ascii_time_code_b) => ascii_time_code_b,
            Err(ascii_time_code_error) => panic!("invalid time code {:?}: {:?}", text, ascii_time_code_error),
        };

        let mut buffer = [0u8; 64];

        match ascii_time_code_b.encode(&mut buffer) {
            Ok(length) => assert_eq!(&buffer[..length], text),
            Err(ascii_time_code_error) => panic!("encoding failed: {:?}", ascii_time_code_error),
        }

        ascii_time_code_b
    }

    #[test]
    fn decodes_complete_time_code() {
        let ascii_time_code_b = round_trip(b"1988-018T17:20:43.123456Z");

        assert_eq!(ascii_time_code_b.year, Some(1988));
        assert_eq!(ascii_time_code_b.day_of_year, Some(18));
        assert_eq!(ascii_time_code_b.time_subset.hour_of_day, Some(17));
        assert_eq!(ascii_time_code_b.time_subset.decimal_fraction_of_second, Some(&b"123456"[..]));
        assert!(ascii_time_code_b.time_code_terminator);
    }

    #[test]
    fn decodes_subsets() {
        for text in [&b"1988-018"[..], b"1988", b"-018", b"17:20", b"1988-018T17", b"-366Z"] {
            round_trip(text);
        }

        assert_eq!(round_trip(b"-018").day_of_year, Some(18));
    }

    #[test]
    fn rejects_invalid_time_codes() {
        assert_eq!(AsciiTimeCodeB::decode(b"1988T17").err(), Some(AsciiTimeCodeError::InvalidSubset));
        assert_eq!(AsciiTimeCodeB::decode(b"2023-366").err(), Some(AsciiTimeCodeError::InvalidDayOfYear));
        assert_eq!(AsciiTimeCodeB::decode(b"-000").err(), Some(AsciiTimeCodeError::InvalidDayOfYear));
        assert_eq!(AsciiTimeCodeB::decode(b"1988-18").err(), Some(AsciiTimeCodeError::InvalidCharacter));
        assert!(AsciiTimeCodeB::decode(b"2024-366").is_ok());
        assert_eq!(AsciiTimeCodeB::new(Some(1988), None, TimeSubset { hour_of_day: Some(1), ..TimeSubset::default() }, false).err(), Some(AsciiTimeCodeError::InvalidSubset));
    }
}
