/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const MICROSECOND_OF_MILLISECOND_MAXIMUM: u32 = 999;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const MILLISECOND_OF_DAY_MAXIMUM: u32 = 86_400_999;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const SECOND_OF_MINUTE_MAXIMUM: u8 = 60;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const MINUTE_OF_HOUR_MAXIMUM: u8 = 59;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const HOUR_OF_DAY_MAXIMUM: u8 = 23;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const DAY_OF_MONTH_MINIMUM: u8 = 1;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const DAY_OF_MONTH_MAXIMUM: u8 = 31;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const DAY_OF_YEAR_MINIMUM: u16 = 1;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const DAY_OF_YEAR_MAXIMUM: u16 = 366;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const MONTH_OF_YEAR_MINIMUM: u8 = 1;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const MONTH_OF_YEAR_MAXIMUM: u8 = 12;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const YEAR_MINIMUM: u16 = 1;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub const YEAR_MAXIMUM: u16 = 9999;

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn is_leap_year(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn day_of_month_maximum(year: Option<u16>, month_of_year: u8) -> Option<u8> {
    match month_of_year {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => {
            match year {
                Some(year) if !is_leap_year(year) => Some(28),
                _ => Some(29), // An unknown year applies the leap year maximum.
            }
        },
        _ => None,
    }
}

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn day_of_year_maximum(year: Option<u16>) -> u16 {
    match year {
        Some(year) if !is_leap_year(year) => 365,
        _ => DAY_OF_YEAR_MAXIMUM, // An unknown year applies the leap year maximum.
    }
}

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn validate_year(year: u16) -> bool {
    (YEAR_MINIMUM..=YEAR_MAXIMUM).contains(&year)
}

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn validate_month_of_year(month_of_year: u8) -> bool {
    (MONTH_OF_YEAR_MINIMUM..=MONTH_OF_YEAR_MAXIMUM).contains(&month_of_year)
}

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn validate_day_of_month(year: Option<u16>, month_of_year: Option<u8>, day_of_month: u8) -> bool {
    let day_of_month_maximum = match month_of_year {
        Some(month_of_year) => {
            match day_of_month_maximum(year, month_of_year) {
                Some(day_of_month_maximum) => day_of_month_maximum,
                None => return false,
            }
        },
        None => DAY_OF_MONTH_MAXIMUM,
    };

    (DAY_OF_MONTH_MINIMUM..=day_of_month_maximum).contains(&day_of_month)
}

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn validate_day_of_year(year: Option<u16>, day_of_year: u16) -> bool {
    (DAY_OF_YEAR_MINIMUM..=day_of_year_maximum(year)).contains(&day_of_year)
}

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn validate_hour_of_day(hour_of_day: u8) -> bool {
    hour_of_day <= HOUR_OF_DAY_MAXIMUM
}

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn validate_minute_of_hour(minute_of_hour: u8) -> bool {
    minute_of_hour <= MINUTE_OF_HOUR_MAXIMUM
}

/// CCSDS 301.0-B-4 - Annex A Range of Segment Counters for Segmented Time Codes
pub fn validate_second_of_minute(second_of_minute: u8) -> bool {
    second_of_minute <= SECOND_OF_MINUTE_MAXIMUM
}

#[cfg(test)]
mod test {
    use crate::range_of_segment_counters::day_of_month_maximum;
    use crate::range_of_segment_counters::day_of_year_maximum;
    use crate::range_of_segment_counters::is_leap_year;
    use crate::range_of_segment_counters::validate_day_of_month;
    use crate::range_of_segment_counters::validate_day_of_year;
    use crate::range_of_segment_counters::validate_hour_of_day;
    use crate::range_of_segment_counters::validate_minute_of_hour;
    use crate::range_of_segment_counters::validate_month_of_year;
    use crate::range_of_segment_counters::validate_second_of_minute;
    use crate::range_of_segment_counters::validate_year;

    #[test]
    fn identifies_leap_years() {
        assert!(is_leap_year(1988));
        assert!(is_leap_year(2000));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2023));
    }

    #[test]
    fn bounds_day_of_month_by_month_and_year() {
        assert_eq!(day_of_month_maximum(Some(2023), 1), Some(31));
        assert_eq!(day_of_month_maximum(Some(2023), 4), Some(30));
        assert_eq!(day_of_month_maximum(Some(2023), 2), Some(28));
        assert_eq!(day_of_month_maximum(Some(2024), 2), Some(29));
        assert_eq!(day_of_month_maximum(None, 2), Some(29));
        assert_eq!(day_of_month_maximum(Some(2024), 13), None);
        assert!(validate_day_of_month(Some(2024), Some(2), 29));
        assert!(!validate_day_of_month(Some(2023), Some(2), 29));
        assert!(!validate_day_of_month(Some(2023), Some(1), 0));
        assert!(validate_day_of_month(None, None, 31));
        assert!(!validate_day_of_month(None, Some(13), 1));
    }

    #[test]
    fn bounds_day_of_year_by_year() {
        assert_eq!(day_of_year_maximum(Some(2023)), 365);
        assert_eq!(day_of_year_maximum(Some(2024)), 366);
        assert!(validate_day_of_year(Some(2024), 366));
        assert!(!validate_day_of_year(Some(2023), 366));
        assert!(!validate_day_of_year(None, 0));
    }

    #[test]
    fn bounds_remaining_counters() {
        assert!(validate_year(1) && validate_year(9999) && !validate_year(0) && !validate_year(10000));
        assert!(validate_month_of_year(12) && !validate_month_of_year(0) && !validate_month_of_year(13));
        assert!(validate_hour_of_day(23) && !validate_hour_of_day(24));
        assert!(validate_minute_of_hour(59) && !validate_minute_of_hour(60));
        assert!(validate_second_of_minute(60) && !validate_second_of_minute(61));
    }
}
